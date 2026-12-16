use std::collections::{BTreeMap, BTreeSet};
use zipeek_core::material::TextSpan;
use zipeek_core::material::{MandarinSentenceAssessment, SentenceDraft};

use serde_json::{Value, from_value, json, to_value};
use zipeek_core::material::{
    Acceptability, SentenceAnalysis, SentenceOrigin, VocabularyObservation,
};
use zipeek_core::{Word, WordId};
use zipeek_db::sentence_bank::SentenceRecord;
use zipeek_exercises::material::{
    BuilderSentenceSource, MaterialPlan, PreparationKind, SentenceSource,
};
use zipeek_exercises::practice_draft::{
    DictionaryFilters, PracticeDraft, VocabularyCollectionRef, VocabularyCombination,
    VocabularyMaterial, VocabularySource,
};

use super::session::{
    PracticeSession, PracticeSessionId, SessionLaunchRequest, SessionPreparationError,
    decode_stored_session, encode_stored_session,
};
use super::{
    BuilderSentenceSnapshot, GrammarMaterialEdit, GrammarSelection, MaterialResolution,
    MaterialValidationFailure, PracticeExerciseOptions, PracticeMaterial, SentenceSnapshot,
    SessionVocabulary, VocabularyPopulation, restore_profile_material,
};

fn ids(first: i64, last: i64) -> BTreeSet<WordId> {
    (first..=last)
        .map(|id| WordId::try_from(id).unwrap())
        .collect()
}

#[test]
fn material_owns_independent_grammar_and_options_only_own_behaviour() {
    let mut material = PracticeMaterial::default();
    let transformation = GrammarSelection::default().toggle(104);
    let narrative = GrammarSelection::default().toggle(130);
    material.apply_grammar_material(GrammarMaterialEdit::Transformation(transformation));
    material.apply_grammar_material(GrammarMaterialEdit::Narrative(narrative));
    assert_eq!(material.transformation_grammar, transformation);
    assert_eq!(material.narrative_grammar, narrative);
    let options = to_value(PracticeExerciseOptions::default()).unwrap();
    assert!(options.get("narrative_patterns").is_none());
    assert!(options["sentence_transformation"].get("patterns").is_none());
    assert_eq!(
        from_value::<PracticeMaterial>(to_value(&material).unwrap()).unwrap(),
        material
    );
}

#[test]
fn overlapping_collections_and_individuals_use_canonical_membership() {
    let first = VocabularyCollectionRef::Personal("a".repeat(32));
    let second = VocabularyCollectionRef::Acquired("lesson-1".parse().unwrap());
    let material = VocabularyMaterial {
        individual_words: ids(1, 4),
        collections: BTreeSet::from([first.clone(), second.clone()]),
        ..Default::default()
    };
    let collections = BTreeMap::from([(first, ids(3, 8)), (second, ids(5, 12))]);
    assert_eq!(
        VocabularyPopulation::membership(&material, &collections, &[]).unwrap(),
        ids(1, 12)
    );
}

#[test]
fn union_deduplicates_and_intersection_below_minimum_blocks_launch() {
    let mut material = VocabularyMaterial {
        dictionary: Some(DictionaryFilters::default()),
        individual_words: ids(1, 12),
        ..Default::default()
    };
    let population = VocabularyPopulation {
        selected: ids(1, 12),
        existing: ids(1, 12),
        eligible: ids(1, 10),
        dictionary_matching: 100,
        dictionary_eligible: 80,
        matching_overlap: 8,
        eligible_overlap: 6,
    };
    let union = MaterialResolution::for_vocabulary(&material, population.clone()).unwrap();
    assert_eq!(
        (union.matching_vocabulary, union.eligible_vocabulary),
        (104, 84)
    );
    assert!(union.ready());
    material.combination = VocabularyCombination::FilterCollections;
    let intersection = MaterialResolution::for_vocabulary(&material, population).unwrap();
    assert_eq!(
        (
            intersection.matching_vocabulary,
            intersection.eligible_vocabulary
        ),
        (8, 6)
    );
    assert_eq!(
        intersection.failures,
        vec![MaterialValidationFailure::BelowMinimum {
            available: 6,
            minimum: 10
        }]
    );
}

#[test]
fn empty_intersection_never_resolves_to_unrestricted_dictionary_material() {
    let material = VocabularyMaterial {
        dictionary: Some(DictionaryFilters::default()),
        individual_words: ids(1, 10),
        combination: VocabularyCombination::FilterCollections,
        ..Default::default()
    };
    for eligible in [BTreeSet::new(), ids(1, 10)] {
        let resolution = MaterialResolution::for_vocabulary(
            &material,
            VocabularyPopulation {
                selected: ids(1, 10),
                existing: ids(1, 10),
                eligible,
                dictionary_matching: 100,
                dictionary_eligible: 80,
                ..Default::default()
            },
        )
        .unwrap();
        assert!(resolution.vocabulary.is_empty());
        assert_eq!(resolution.eligible_vocabulary, 0);
        assert!(!resolution.ready());
    }
}

#[test]
fn unavailable_identities_remain_failures_even_when_minimum_is_met() {
    let material = VocabularyMaterial {
        individual_words: ids(1, 11),
        ..Default::default()
    };
    let resolution = MaterialResolution::for_vocabulary(
        &material,
        VocabularyPopulation {
            selected: ids(1, 11),
            existing: ids(1, 10),
            eligible: ids(1, 10),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(resolution.matching_vocabulary, 10);
    assert_eq!(resolution.eligible_vocabulary, 10);
    assert_eq!(
        resolution.failures,
        vec![MaterialValidationFailure::UnavailableWords(ids(11, 11))]
    );
    assert!(!resolution.ready());
}

#[test]
fn empty_and_unavailable_collections_are_distinct() {
    let reference = VocabularyCollectionRef::Personal("b".repeat(32));
    let material = VocabularyMaterial {
        collections: BTreeSet::from([reference.clone()]),
        ..Default::default()
    };
    assert_eq!(
        VocabularyPopulation::membership(&material, &BTreeMap::new(), &[]),
        Err(MaterialValidationFailure::UnavailableCollection(
            reference.clone()
        ))
    );
    assert_eq!(
        VocabularyPopulation::membership(
            &material,
            &BTreeMap::from([(reference.clone(), BTreeSet::new())]),
            &[]
        ),
        Err(MaterialValidationFailure::EmptyCollection(reference))
    );
}

#[test]
fn large_dictionary_population_stays_query_backed_and_separate_from_preparation_pool() {
    let material = VocabularyMaterial {
        dictionary: Some(DictionaryFilters::default()),
        ..Default::default()
    };
    let mut resolution = MaterialResolution::for_vocabulary(
        &material,
        VocabularyPopulation {
            dictionary_matching: 50_000,
            dictionary_eligible: 40_000,
            ..Default::default()
        },
    )
    .unwrap();
    resolution.add_candidates("matching".into(), 128, 4);
    assert_eq!(resolution.eligible_vocabulary, 40_000);
    assert_eq!(resolution.candidates[0].available, Some(128));
    assert!(resolution.vocabulary.filters().is_some());
    assert!(resolution.vocabulary.words().is_none());
    assert!(resolution.ready());
}

#[test]
fn explicit_membership_is_bounded_after_deduplication() {
    let reference = VocabularyCollectionRef::Personal("c".repeat(32));
    let material = VocabularyMaterial {
        collections: BTreeSet::from([reference.clone()]),
        individual_words: ids(1, 1000),
        ..Default::default()
    };
    assert_eq!(
        VocabularyPopulation::membership(
            &material,
            &BTreeMap::from([(reference.clone(), ids(1, 1000))]),
            &[]
        )
        .unwrap()
        .len(),
        1000
    );
    assert_eq!(
        VocabularyPopulation::membership(
            &material,
            &BTreeMap::from([(reference, ids(1, 1001))]),
            &[]
        ),
        Err(MaterialValidationFailure::TooManyWords)
    );
}

#[test]
fn mixed_exercises_keep_population_and_candidate_minimums_distinct() {
    let mut draft = PracticeDraft::default();
    draft.exercise_ids =
        BTreeSet::from(["sentence-builder".into(), "type".into(), "matching".into()]);
    let plan = MaterialPlan::from_draft(&draft).unwrap();
    assert!(plan.has_authored_content());
    assert!(plan.vocabulary.is_some());
    let mut resolution = MaterialResolution::new(
        SessionVocabulary::dictionary(DictionaryFilters::default()).unwrap(),
        100,
        100,
        BTreeSet::new(),
        true,
    );
    resolution.add_candidates("type".into(), 1, 1);
    resolution.add_candidates("matching".into(), 3, 4);
    assert_eq!(resolution.minimum_vocabulary, 10);
    assert_eq!(
        resolution.failures,
        vec![MaterialValidationFailure::InsufficientCandidates {
            exercise_id: "matching".into(),
            available: 3,
            minimum: 4
        }]
    );
    assert!(!resolution.ready());
}

#[test]
fn profile_restoration_preserves_both_grammar_groups_and_other_fields() {
    let transformation = GrammarSelection::default().toggle(104);
    let narrative = GrammarSelection::default().toggle(130);
    let mut options = to_value(PracticeExerciseOptions::default()).unwrap();
    options["sentence_transformation"]["patterns"] = to_value(transformation).unwrap();
    options["narrative_patterns"] = to_value(narrative).unwrap();
    let mut record = json!({"name": "My profile", "options": options, "personal_set": null, "acquired_set": null, "hsk": [[3, 1]], "categories": [], "parts_of_speech": [], "sentence_source": "all"});
    restore_profile_material(&mut record).unwrap();
    let material: PracticeMaterial = from_value(record["material"].clone()).unwrap();
    assert_eq!(material.transformation_grammar, transformation);
    assert_eq!(material.narrative_grammar, narrative);
    assert_eq!(record["name"], "My profile");
    assert!(record["options"].get("narrative_patterns").is_none());
    let restored = record.clone();
    restore_profile_material(&mut record).unwrap();
    assert_eq!(record, restored);
}

#[test]
fn active_session_restoration_and_replay_preserve_per_configuration_grammar() {
    let exercises = BTreeSet::from([
        "sentence-transformation".into(),
        "story-builder".into(),
        "reading-comprehension".into(),
    ]);
    let id: PracticeSessionId = "018f0000-0000-7000-8000-000000000001".parse().unwrap();
    let session = PracticeSession::new(
        id.clone(),
        &exercises,
        3,
        17,
        SessionVocabulary::dictionary(DictionaryFilters::default()).unwrap(),
    )
    .unwrap();
    let transformation = GrammarSelection::default().toggle(104);
    let narrative = GrammarSelection::default().toggle(130);
    let reading = GrammarSelection::default().toggle(28);
    let mut record = to_value(&session).unwrap();
    record.as_object_mut().unwrap().remove("material");
    for configuration in record["exercise_configurations"]
        .as_object_mut()
        .unwrap()
        .values_mut()
    {
        match configuration["kind"].as_str().unwrap() {
            "sentence_transformation" => {
                configuration["settings"]["patterns"] = to_value(transformation).unwrap()
            }
            "story_builder" => {
                configuration["settings"] = json!([configuration["settings"].clone(), narrative])
            }
            "reading_comprehension" => {
                configuration["settings"] = json!([configuration["settings"].clone(), reading])
            }
            _ => unreachable!(),
        }
    }
    let mut restored = decode_stored_session(id.as_str(), &record.to_string()).unwrap();
    assert_eq!(restored.steps, session.steps);
    assert_eq!(restored.revision, session.revision);
    assert_eq!(
        restored
            .material
            .transformation_for("sentence-transformation"),
        transformation
    );
    assert_eq!(restored.material.narrative_for("story-builder"), narrative);
    assert_eq!(
        restored.material.narrative_for("reading-comprehension"),
        reading
    );
    let encoded = encode_stored_session(&restored).unwrap();
    assert_eq!(
        decode_stored_session(id.as_str(), &encoded).unwrap(),
        restored
    );
    while !restored.is_completed() {
        restored.skip_current().unwrap();
    }
    let replay = restored
        .replay("018f0000-0000-7000-8000-000000000002".parse().unwrap(), 29)
        .unwrap();
    assert_eq!(replay.material, restored.material);
    assert_eq!(replay.vocabulary, restored.vocabulary);
    assert_eq!(
        replay.exercise_configurations,
        restored.exercise_configurations
    );
    assert!(replay.steps.iter().all(|step| step.outcome.is_none()));
    let wire: Value = serde_json::from_str(&encoded).unwrap();
    assert!(
        wire["exercise_configurations"]["sentence-transformation"]["settings"]
            .get("patterns")
            .is_none()
    );
}

#[test]
fn mixed_visual_and_listening_requirements_use_exercise_owned_candidates() {
    let mut draft = PracticeDraft::default();
    draft.exercise_ids = BTreeSet::from([
        "image-vocabulary".into(),
        "listening-choice".into(),
        "sentence-builder".into(),
    ]);
    let plan = MaterialPlan::from_draft(&draft).unwrap();
    let words = (1..=10)
        .map(|id| Word {
            id: WordId::try_from(id).unwrap(),
            simplified: char::from_u32(0x4e00 + id as u32).unwrap().to_string(),
            pinyin: "han4".into(),
            english: Some(format!("meaning{id}")),
            traditional: None,
            pinyin_numeric: None,
            part_of_speech: Vec::new(),
            hsk2_level: None,
            hsk3_level: None,
            frequency: None,
        })
        .collect::<Vec<_>>();
    let mut options = PracticeExerciseOptions::default();
    options.image_vocabulary.grid_size = 4;
    let mut resolution = MaterialResolution::new(
        SessionVocabulary::dictionary(DictionaryFilters::default()).unwrap(),
        100,
        100,
        BTreeSet::new(),
        true,
    );
    resolution
        .resolve_word_candidates(&plan, options, &words)
        .unwrap();
    let visual = resolution
        .candidates
        .iter()
        .find(|candidate| candidate.exercise_id == "image-vocabulary")
        .unwrap();
    let listening = resolution
        .candidates
        .iter()
        .find(|candidate| candidate.exercise_id == "listening-choice")
        .unwrap();
    assert_eq!((visual.available, visual.minimum), (Some(0), 16));
    assert_eq!((listening.available, listening.minimum), (Some(10), 3));
    assert!(
        !resolution
            .candidates
            .iter()
            .any(|candidate| candidate.exercise_id == "sentence-builder")
    );
    assert!(!resolution.ready());
}

#[test]
fn malformed_profile_grammar_is_rejected_without_resetting_it() {
    let mut options = to_value(PracticeExerciseOptions::default()).unwrap();
    let mut record = json!({"options": options, "personal_set": null, "acquired_set": null, "hsk": [[3, 1]], "categories": [], "parts_of_speech": []});
    assert!(restore_profile_material(&mut record).is_err());
    options = Value::String("invalid".into());
    let mut record = json!({"options": options, "personal_set": null, "acquired_set": null, "hsk": [[3, 1]], "categories": [], "parts_of_speech": []});
    assert!(restore_profile_material(&mut record).is_err());
}

#[test]
fn composed_acquired_and_recall_material_retain_exercise_restrictions() {
    let mut draft = PracticeDraft::default();
    draft.exercise_ids = BTreeSet::from(["type".into()]);
    draft.material.vocabulary = VocabularySource::Composed(VocabularyMaterial {
        collections: BTreeSet::from([VocabularyCollectionRef::Acquired(
            "lesson-1".parse().unwrap(),
        )]),
        ..Default::default()
    });
    assert!(matches!(
        SessionLaunchRequest::new(draft.clone(), PracticeExerciseOptions::default(), 0, 5000),
        Err(SessionPreparationError::UnsupportedAcquiredVocabulary)
    ));
    draft.material.vocabulary = VocabularySource::Composed(VocabularyMaterial {
        include_recall: true,
        ..Default::default()
    });
    assert!(matches!(
        SessionLaunchRequest::new(draft, PracticeExerciseOptions::default(), 0, 5000),
        Err(SessionPreparationError::UnsupportedRecallReview)
    ));
}

#[test]
fn saved_builder_is_independent_of_generated_transformation() {
    let mut draft = PracticeDraft::default();
    draft.exercise_ids = ["sentence-builder", "sentence-transformation"]
        .map(str::to_owned)
        .into_iter()
        .collect();
    draft.material.builder_sentences = BuilderSentenceSource::Saved(SentenceSource::AllSaved);
    let plan = MaterialPlan::from_draft(&draft).unwrap();
    assert!(plan.vocabulary.is_some());
    assert_eq!(
        plan.sentences,
        Some(SentenceSource::GeneratedFromVocabulary)
    );
    assert_eq!(plan.builder_sentences, Some(SentenceSource::AllSaved));
    assert!(
        plan.exercises
            .iter()
            .any(|entry| entry.exercise_id == "sentence-builder"
                && entry.preparation == PreparationKind::SavedBuilder)
    );
    draft.exercise_ids.remove("sentence-transformation");
    let plan = MaterialPlan::from_draft(&draft).unwrap();
    assert!(plan.vocabulary.is_none());
    assert!(plan.sentences.is_none());
    assert!(!plan.requires_text_ai());
}

#[test]
fn older_material_defaults_to_authored_builder() {
    let mut value = to_value(PracticeMaterial::default()).unwrap();
    value.as_object_mut().unwrap().remove("builder_sentences");
    let material = from_value::<PracticeMaterial>(value).unwrap();
    assert_eq!(material.builder_sentences, BuilderSentenceSource::BuiltIn);
}

#[test]
fn saved_builder_preparation_survives_storage_and_replay() {
    let record = SentenceRecord {
        id: "1".into(),
        revision: "1".into(),
        origin: SentenceOrigin::Manual,
        draft: SentenceDraft::new_mandarin(
            "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}",
            Some("I go to school."),
        )
        .unwrap(),
        mandarin_assessment: Some(MandarinSentenceAssessment {
            acceptability: Acceptability::Natural,
            explanation: "Natural statement.".into(),
            pinyin: "Wǒ qù xuéxiào.".into(),
            analysis: SentenceAnalysis {
                translation: "I go to school.".into(),
                alternatives: vec!["I am going to school.".into()],
                features: vec!["Subject–verb–object".into()],
                nuance: vec!["The tense depends on context.".into()],

                estimated_hsk: Some(1),
                rationale: "Basic verb phrase.".into(),
                vocabulary: [
                    ("我", "wǒ", "I"),
                    ("去", "qù", "go"),
                    ("学校", "xuéxiào", "school"),
                ]
                .into_iter()
                .enumerate()
                .map(
                    |(position, (hanzi, pinyin, meaning))| VocabularyObservation {
                        span: TextSpan::new(
                            position as u32,
                            position as u32 + hanzi.chars().count() as u32,
                        )
                        .unwrap(),
                        hanzi: hanzi.into(),
                        pinyin: pinyin.into(),
                        meaning: meaning.into(),
                    },
                )
                .collect(),
                grammar: vec![],
                notes: vec!["Use context for tense.".into()],
            },
        }),
    };
    let source = SentenceSnapshot::new(vec![record]).unwrap();
    let snapshot = BuilderSentenceSnapshot::prepare(&source).unwrap().unwrap();
    let challenge = snapshot.challenge(0, 0).unwrap();
    assert_eq!(challenge.hanzi(), "我去学校。");
    assert_eq!(challenge.pinyin(), "Wǒ qù xuéxiào.");
    assert!(challenge.grade(&[0, 1, 2]));
    assert!(!challenge.grade(challenge.bank_order()));
    let mut draft = PracticeDraft::default();
    draft.exercise_ids = ["sentence-builder".to_owned()].into_iter().collect();
    draft.material.builder_sentences = BuilderSentenceSource::Saved(SentenceSource::AllSaved);
    let launch =
        SessionLaunchRequest::new(draft, PracticeExerciseOptions::default(), 0, 5000).unwrap();
    assert!(!launch.plan().requires_text_ai());
    let id: PracticeSessionId = "018f0000-0000-7000-8000-000000000001".parse().unwrap();
    let session = launch
        .prepare(
            id.clone(),
            17,
            SessionVocabulary::none(),
            None,
            Some(snapshot.clone()),
        )
        .unwrap();
    let encoded = encode_stored_session(&session).unwrap();
    let mut restored = decode_stored_session(id.as_str(), &encoded).unwrap();
    assert_eq!(restored, session);
    while !restored.is_completed() {
        restored.skip_current().unwrap();
    }
    let replay = restored
        .replay("018f0000-0000-7000-8000-000000000002".parse().unwrap(), 29)
        .unwrap();
    assert_eq!(replay.builder_sentences, Some(snapshot));
    assert_eq!(replay.material, restored.material);
}
