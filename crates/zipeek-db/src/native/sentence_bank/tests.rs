use super::*;
use crate::dictionary::{DICTIONARY_WRITING_PROFILE, DictionaryWritingProfileRow};
use crate::native::{DatabaseSession, QueryParameters};
use crate::native::{Environment, Parameters, StorageLocation, learning::NativeLearningRepository};
use crate::sentence_bank::{
    NewSentence, NewSentenceSet, SentenceBankMutation, SentenceBankQuery, SentenceBankResponse,
    SentenceRecord, SentenceSetRecord, SetTarget,
};
use zipeek_core::material::*;

const MISSING: &str = "9223372036854775807";

fn sentence(id: &str) -> SentenceRecord {
    SentenceRecord {
        id: id.into(),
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
                nuance: vec!["The tense is determined by context.".into()],

                estimated_hsk: Some(1),
                rationale: "Basic verb phrase.".into(),
                vocabulary: vec![
                    VocabularyObservation {
                        hanzi: "我".into(),
                        span: TextSpan::new(0, 1).unwrap(),
                        pinyin: "wǒ".into(),
                        meaning: "I".into(),
                    },
                    VocabularyObservation {
                        hanzi: "去".into(),
                        span: TextSpan::new(1, 2).unwrap(),
                        pinyin: "qù".into(),
                        meaning: "go".into(),
                    },
                    VocabularyObservation {
                        hanzi: "学校".into(),
                        span: TextSpan::new(2, 4).unwrap(),
                        pinyin: "xuéxiào".into(),
                        meaning: "school".into(),
                    },
                ],
                grammar: vec![GrammarObservation {
                    pattern: "去 + destination".into(),
                    explanation: "The verb precedes the destination.".into(),
                    example_fragment: "去学校".into(),
                    span: TextSpan::new(1, 4).unwrap(),
                }],
                notes: vec!["Use context to determine the intended tense.".into()],
            },
        }),
    }
}

fn replace_text(record: &mut SentenceRecord, text: String) {
    let primary = record.draft.primary_form();
    let form = WrittenForm::new(
        primary.language_code().clone(),
        primary.orthography_code().clone(),
        text,
    )
    .unwrap();
    record.draft = SentenceDraft::new(vec![form], record.draft.intended_meaning()).unwrap();
}

fn other_sentence() -> SentenceRecord {
    let mut record = sentence("2");
    replace_text(&mut record, "我上学。".to_owned());
    record.mandarin_assessment.as_mut().unwrap().pinyin = "Wǒ shàngxué.".into();
    record
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary
        .truncate(1);
    record
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary
        .push(VocabularyObservation {
            hanzi: "上学".into(),
            span: TextSpan::new(1, 3).unwrap(),
            pinyin: "shàngxué".into(),
            meaning: "go to school".into(),
        });
    record
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .grammar
        .clear();
    record
}

fn get_sentence(repository: &NativeSentenceBank<'_>, id: &str) -> Vec<SentenceRecord> {
    let SentenceBankResponse::Sentences(records) = repository
        .query(SentenceBankQuery::GetSentence { id: id.into() })
        .unwrap()
    else {
        panic!("expected sentences");
    };
    records
}

fn get_set(repository: &NativeSentenceBank<'_>, id: &str) -> Vec<SentenceSetRecord> {
    let SentenceBankResponse::Sets(records) = repository
        .query(SentenceBankQuery::GetSet { id: id.into() })
        .unwrap()
    else {
        panic!("expected Sentence Sets");
    };
    records
}

fn create_sentence(
    repository: &NativeSentenceBank<'_>,
    record: &SentenceRecord,
    add_to: Option<SetTarget>,
) -> SentenceRecord {
    let response = repository.mutate(insert(record, add_to)).unwrap();
    let SentenceBankResponse::Sentences(mut records) = response else {
        panic!("expected sentence")
    };
    assert_eq!(records.len(), 1);
    records.remove(0)
}

fn insert(record: &SentenceRecord, add_to: Option<SetTarget>) -> SentenceBankMutation {
    SentenceBankMutation::InsertSentence {
        sentence: Box::new(NewSentence::new(
            record.origin,
            record.material().unwrap().content(),
        )),
        add_to,
    }
}

fn create_set(
    repository: &NativeSentenceBank<'_>,
    name: &str,
    members: Vec<String>,
) -> SentenceSetRecord {
    let response = repository
        .mutate(SentenceBankMutation::CreateSet {
            set: NewSentenceSet {
                name: name.into(),
                members,
            },
        })
        .unwrap();
    let SentenceBankResponse::Sets(mut records) = response else {
        panic!("expected set")
    };
    assert_eq!(records.len(), 1);
    records.remove(0)
}

fn target(set: &SentenceSetRecord) -> SetTarget {
    SetTarget {
        id: set.id.clone(),
        expected_revision: set.revision.clone(),
    }
}

#[test]
fn sentence_bank_round_trip_membership_revisions_and_history_independence() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let history = NativeLearningRepository::new(&connection);
    history.initialize().unwrap();
    history.initialize().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    let mut travel = create_set(&repository, "Travel", Vec::new());
    let original = create_sentence(&repository, &sentence("1"), Some(target(&travel)));
    assert_eq!(
        get_sentence(&repository, &original.id),
        vec![original.clone()]
    );
    assert!(
        repository
            .mutate(insert(&other_sentence(), Some(target(&travel))))
            .is_err()
    );
    travel.members.push(original.id.clone());
    travel.revision = "2".into();
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    let second = create_sentence(&repository, &other_sentence(), Some(target(&travel)));
    assert_ne!(second.id, original.id);
    travel.members.push(second.id.clone());
    travel.revision = "3".into();
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    let daily = create_set(
        &repository,
        "Daily",
        vec![second.id.clone(), original.id.clone()],
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSetSentences {
                id: daily.id.clone(),
                offset: 0,
                limit: 100,
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::PracticeSentences {
                set_id: Some(daily.id.clone()),
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![second.clone(), original.clone()])
    );
    let SentenceBankResponse::Sentences(snapshot) = repository
        .query(SentenceBankQuery::PracticeSentences { set_id: None })
        .unwrap()
    else {
        panic!("expected sentences")
    };
    assert_eq!(snapshot.len(), 2);
    assert!(snapshot.contains(&original));
    assert!(snapshot.contains(&second));
    let mut duplicate = original.clone();
    let text = duplicate.draft.text().replace('\u{3002}', ".");
    replace_text(&mut duplicate, text);
    assert!(repository.mutate(insert(&duplicate, None)).is_err());
    assert_eq!(
        repository
            .query(SentenceBankQuery::FindSentence {
                form: duplicate.draft.primary_form().clone()
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![original.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSentences {
                search: "xu\u{e9}xi\u{e0}o".into(),
                offset: 0,
                limit: 5
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![original.clone()])
    );
    let mut changed = travel.clone();
    changed.revision = "4".into();
    changed.name = "Transport".into();
    changed.members.reverse();
    let mut invalid = changed.clone();
    invalid.members.push(MISSING.into());
    assert!(
        repository
            .mutate(SentenceBankMutation::ReplaceSet {
                set: invalid,
                expected_revision: "3".into()
            })
            .is_err()
    );
    assert_eq!(get_set(&repository, &travel.id), vec![travel.clone()]);
    repository
        .mutate(SentenceBankMutation::ReplaceSet {
            set: changed.clone(),
            expected_revision: "3".into(),
        })
        .unwrap();
    assert_eq!(get_set(&repository, &travel.id), vec![changed]);
    let mut revised = original.clone();
    revised.revision = "2".into();
    let text = revised.draft.text().replace('\u{3002}', "\u{ff01}");
    replace_text(&mut revised, text);
    revised.mandarin_assessment.as_mut().unwrap().pinyin =
        "W\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o!".into();
    let replace = SentenceBankMutation::ReplaceSentence {
        sentence: Box::new(revised.clone()),
        expected_revision: "1".into(),
    };
    repository.mutate(replace.clone()).unwrap();
    assert!(repository.mutate(replace).is_err());
    history.erase_progress().unwrap();
    history.erase().unwrap();
    assert_eq!(get_sentence(&repository, &original.id), vec![revised]);
    assert_eq!(get_set(&repository, &daily.id), vec![daily.clone()]);
    repository
        .mutate(SentenceBankMutation::DeleteSet {
            id: travel.id.clone(),
            expected_revision: "4".into(),
        })
        .unwrap();
    assert!(get_set(&repository, &travel.id).is_empty());
    assert_eq!(get_sentence(&repository, &second.id), vec![second]);
    repository
        .mutate(SentenceBankMutation::DeleteSentence {
            id: original.id.clone(),
            expected_revision: "2".into(),
        })
        .unwrap();
    assert!(get_sentence(&repository, &original.id).is_empty());
    let mut daily = daily;
    daily.revision = "2".into();
    daily.members.retain(|id| id != &original.id);
    assert_eq!(get_set(&repository, &daily.id), vec![daily]);
}

#[test]
fn failure_after_sentence_insert_rolls_back_the_entire_mutation() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    repository.initialize().unwrap();
    let original = create_sentence(&repository, &sentence("1"), None);
    connection.execute("CREATE UNIQUE INDEX test_unique_translation ON sentence_translations(language_code, kind, text)", Parameters::None).unwrap();
    assert!(repository.mutate(insert(&other_sentence(), None)).is_err());
    let SentenceBankResponse::Sentences(records) = repository
        .query(SentenceBankQuery::PracticeSentences { set_id: None })
        .unwrap()
    else {
        panic!("expected sentences")
    };
    assert_eq!(records, vec![original]);
}

#[test]
fn malformed_analysis_never_produces_a_write_plan() {
    let record = sentence("1");
    let mut input = NewSentence::new(record.origin, record.material().unwrap().content());
    input
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary[0]
        .hanzi = "\u{82f9}\u{679c}".into();
    assert!(
        SentenceBankMutation::InsertSentence {
            sentence: Box::new(input),
            add_to: None
        }
        .plan(Some("1"))
        .is_err()
    );
    assert!(
        SentenceBankMutation::CreateSet {
            set: NewSentenceSet {
                name: "Travel".into(),
                members: vec!["1".into(), "1".into()]
            }
        }
        .plan(Some("1"))
        .is_err()
    );
    assert!(
        SentenceBankQuery::ListSentences {
            search: String::new(),
            offset: 0,
            limit: 101
        }
        .plan()
        .is_err()
    );
}

#[test]
fn attaching_an_assessed_sentence_checks_both_revisions_without_copying_content() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    NativeLearningRepository::new(&connection)
        .initialize()
        .unwrap();
    let repository = NativeSentenceBank::new(&connection);
    let original = create_sentence(&repository, &sentence("1"), None);
    let travel = create_set(&repository, "Travel", Vec::new());
    let mut stale = original.clone();
    stale.revision = "2".into();
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(stale),
                target: target(&travel)
            })
            .is_err()
    );
    let attach = SentenceBankMutation::AttachSentence {
        sentence: Box::new(original.clone()),
        target: target(&travel),
    };
    repository.mutate(attach.clone()).unwrap();
    assert!(repository.mutate(attach).is_err());
    assert_eq!(
        get_sentence(&repository, &original.id),
        vec![original.clone()]
    );
    let saved = get_set(&repository, &travel.id);
    assert_eq!(saved[0].members, vec![original.id.clone()]);
    assert_eq!(saved[0].revision, "2");
    assert!(
        repository
            .mutate(SentenceBankMutation::AttachSentence {
                sentence: Box::new(original),
                target: target(&saved[0])
            })
            .is_err()
    );
    assert_eq!(get_set(&repository, &travel.id), saved);
}

#[test]
fn sequence_ids_beyond_javascript_precision_and_repeated_occurrences_round_trip() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    connection
        .execute("DROP SEQUENCE sentence_ids", Parameters::None)
        .unwrap();
    connection
        .execute(
            "CREATE SEQUENCE sentence_ids START 9007199254740993",
            Parameters::None,
        )
        .unwrap();
    connection
        .execute("DROP SEQUENCE sentence_set_ids", Parameters::None)
        .unwrap();
    connection
        .execute(
            "CREATE SEQUENCE sentence_set_ids START 9223372036854775806",
            Parameters::None,
        )
        .unwrap();
    let travel = create_set(&repository, "Exact identities", Vec::new());
    assert_eq!(travel.id, "9223372036854775806");
    let mut input = sentence("1");
    replace_text(
        &mut input,
        "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{ff0c}\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}"
            .to_owned(),
    );
    input.mandarin_assessment.as_mut().unwrap().pinyin =
        "W\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o, w\u{1d2} q\u{f9} xu\u{e9}xi\u{e0}o.".into();
    let mut repeated = input
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary[0]
        .clone();
    repeated.span = TextSpan::new(5, 6).unwrap();
    input
        .mandarin_assessment
        .as_mut()
        .unwrap()
        .analysis
        .vocabulary
        .push(repeated);
    let saved = create_sentence(&repository, &input, Some(target(&travel)));
    assert_eq!(saved.id, "9007199254740993");
    assert_eq!(
        saved
            .mandarin_assessment
            .as_ref()
            .unwrap()
            .analysis
            .vocabulary
            .len(),
        4
    );
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved.clone()]);
    assert_eq!(
        get_set(&repository, &travel.id)[0].members,
        vec![saved.id.clone()]
    );
    let mut stale = saved.clone();
    stale.revision = "2".into();
    replace_text(
        &mut stale,
        "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}".to_owned(),
    );
    assert!(
        repository
            .mutate(SentenceBankMutation::ReplaceSentence {
                sentence: Box::new(stale),
                expected_revision: "1".into()
            })
            .is_err()
    );
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved]);
}

fn written(language: &str, orthography: &str, text: &str) -> WrittenForm {
    WrittenForm::new(
        language.parse().unwrap(),
        orthography.parse().unwrap(),
        text.to_owned(),
    )
    .unwrap()
}

fn unassessed(forms: Vec<WrittenForm>) -> SentenceRecord {
    SentenceRecord {
        id: "1".into(),
        revision: "1".into(),
        origin: SentenceOrigin::Manual,
        draft: SentenceDraft::new(forms, None).unwrap(),
        mandarin_assessment: None,
    }
}

#[test]
fn multilingual_forms_round_trip_search_and_replacement_preserve_primary_semantics() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    for (language, text) in [
        ("eng", "  Hello world!  "),
        ("jpn", "\u{3053}\u{3093}\u{306b}\u{3061}\u{306f}"),
        ("kor", "\u{c548}\u{b155}"),
        ("ara", "\u{645}\u{631}\u{62d}\u{628}\u{627}"),
    ] {
        let input = unassessed(vec![written(language, "standard", text)]);
        let transported: SentenceRecord =
            serde_json::from_slice(&serde_json::to_vec(&input).unwrap()).unwrap();
        assert_eq!(transported, input);
        let saved = create_sentence(&repository, &input, None);
        assert_eq!(saved.draft, input.draft);
        assert!(saved.mandarin_assessment.is_none());
        assert_eq!(get_sentence(&repository, &saved.id), vec![saved]);
    }
    let mut input = unassessed(vec![
        written(
            "cmn",
            "simplified",
            "\u{6211}\u{53bb}\u{5b66}\u{6821}\u{3002}",
        ),
        written(
            "cmn",
            "traditional",
            "\u{6211}\u{53bb}\u{5b78}\u{6821}\u{3002}",
        ),
    ]);
    input.draft = SentenceDraft::new(input.draft.forms().to_vec(), Some("School context")).unwrap();
    let mut saved = create_sentence(&repository, &input, None);
    assert_eq!(saved.draft, input.draft);
    assert_eq!(
        repository
            .query(SentenceBankQuery::FindSentence {
                form: saved.draft.forms()[1].clone()
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![saved.clone()])
    );
    assert_eq!(
        repository
            .query(SentenceBankQuery::ListSentences {
                search: "\u{5b78}".into(),
                offset: 0,
                limit: 10
            })
            .unwrap(),
        SentenceBankResponse::Sentences(vec![saved.clone()])
    );
    let mut forms = saved.draft.forms().to_vec();
    forms.reverse();
    saved.draft = SentenceDraft::new(forms, saved.draft.intended_meaning()).unwrap();
    saved.revision = "2".into();
    repository
        .mutate(SentenceBankMutation::ReplaceSentence {
            sentence: Box::new(saved.clone()),
            expected_revision: "1".into(),
        })
        .unwrap();
    assert_eq!(get_sentence(&repository, &saved.id), vec![saved.clone()]);
    repository
        .mutate(SentenceBankMutation::DeleteSentence {
            id: saved.id.clone(),
            expected_revision: "2".into(),
        })
        .unwrap();
    assert!(get_sentence(&repository, &saved.id).is_empty());
}

#[test]
fn duplicate_detection_scopes_language_and_orthography_and_rejects_secondary_collisions() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let english = create_sentence(
        &repository,
        &unassessed(vec![written("eng", "standard", "same")]),
        None,
    );
    let japanese = create_sentence(
        &repository,
        &unassessed(vec![written("jpn", "standard", "same")]),
        None,
    );
    assert_ne!(english.id, japanese.id);
    assert!(
        repository
            .mutate(insert(
                &unassessed(vec![
                    written("eng", "standard", "other"),
                    written("eng", "standard", "same")
                ]),
                None
            ))
            .is_err()
    );
    let simple = create_sentence(
        &repository,
        &unassessed(vec![written("cmn", "simplified", "\u{6211}.")]),
        None,
    );
    let traditional = create_sentence(
        &repository,
        &unassessed(vec![written("cmn", "traditional", "\u{6211}.")]),
        None,
    );
    assert_ne!(simple.id, traditional.id);
    assert!(
        repository
            .mutate(insert(
                &unassessed(vec![written("cmn", "simplified", "\u{6211}\u{3002}")]),
                None
            ))
            .is_err()
    );
    let draft = SentenceDraft::new(vec![written("eng", "standard", "English")], None).unwrap();
    let assessment = sentence("1").mandarin_assessment.unwrap();
    assert!(ValidatedSentence::new(draft, Some(assessment)).is_err());
}

#[test]
fn dictionary_writing_profile_projects_canonical_registry_and_rejects_unknown_admission() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let session = DatabaseSession::new(&connection);
    let registry_schema = include_str!("../../dictionary/schema.sql")
        .split("CREATE TABLE lexical_entries")
        .next()
        .unwrap();
    session
        .execute_batch("dictionary registries", registry_schema)
        .unwrap();
    session.execute("INSERT INTO dictionary_language VALUES (1, 'cmn', 'cmn', 'Mandarin Chinese', 'Mandarin')").unwrap();
    session
        .execute("INSERT INTO writing_systems VALUES ('han', 'Chinese writing')")
        .unwrap();
    session.execute("INSERT INTO orthographies VALUES ('simplified', 'Simplified Chinese', 'han', NULL), ('traditional', 'Traditional Chinese', 'han', NULL)").unwrap();
    let mut rows: Vec<DictionaryWritingProfileRow> = session
        .read_rows(DICTIONARY_WRITING_PROFILE, QueryParameters::EMPTY, None)
        .unwrap();
    let profile = rows.remove(0).profile().unwrap();
    assert_eq!(profile.language_code.as_str(), "cmn");
    assert_eq!(
        profile
            .orthographies
            .iter()
            .map(|item| item.code.as_str())
            .collect::<Vec<_>>(),
        vec!["simplified", "traditional"]
    );
    assert!(profile.admits(&written("cmn", "traditional", "\u{5b78}\u{6821}")));
    assert!(!profile.admits(&written("cmn", "unknown", "\u{5b78}\u{6821}")));
    assert!(!profile.admits(&written("jpn", "standard", "\u{5b66}\u{6821}")));
}

#[test]
fn malformed_form_order_or_normalized_key_fails_read_back() {
    let environment = Environment::new().unwrap();
    let database = environment.open(StorageLocation::InMemory).unwrap();
    let connection = database.connect().unwrap();
    let repository = NativeSentenceBank::new(&connection);
    repository.initialize().unwrap();
    let saved = create_sentence(
        &repository,
        &unassessed(vec![written("eng", "standard", "Exact")]),
        None,
    );
    assert_eq!(saved.id, "1");
    connection
        .execute(
            "UPDATE sentence_forms SET normalized_text = 'wrong' WHERE sentence_id = 1",
            Parameters::None,
        )
        .unwrap();
    assert!(
        repository
            .query(SentenceBankQuery::GetSentence {
                id: saved.id.clone()
            })
            .is_err()
    );
    connection
        .execute(
            "UPDATE sentence_forms SET normalized_text = text, position = 9 WHERE sentence_id = 1",
            Parameters::None,
        )
        .unwrap();
    assert!(
        repository
            .query(SentenceBankQuery::GetSentence { id: saved.id })
            .is_err()
    );
}
