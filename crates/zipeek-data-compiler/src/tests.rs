use zipeek_core::cedict::normalize_pronunciation;
use std::env;
use std::{
    fmt::Write,
    fs,
    io::Cursor,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use sha2::{Digest, Sha256};
use zipeek_data_protocol::{
    CategoryId, Dictionary, EntryExampleSentence, ExampleSentence, ExampleSentenceId, LexicalEntry,
    LexicalEntryId, ReviewStatus, SenseId, SentenceSourceKind, SourceKind, UsageExample,
    ValidationError, validate_dictionary,
};

use crate::{digest::sha256_hex, editorial, error::CompilerError, jsonl, sources, visual};
use zipeek_data_protocol::visual::*;
use zipeek_data_protocol::ModelProvenance;

const ENTRY: &str = r#"{"id":1,"simplified":"测试","traditional":"測試","pinyin":"ce4 shi4","kind":"word","hsk":{"hsk2":1,"hsk3":7},"senses":[{"id":1,"glosses":["synthetic fixture"],"parts_of_speech":["noun"],"grammar":[{"pattern_id":0,"role":"fixed_component"}]}],"sources":[{"snapshot_id":1,"record_id":1}],"review_status":"pending"}"#;

#[test]
fn sentence_sidecars_compile_export_and_recompile_without_duplication_or_input_rewrites() {
    let directory = TestDirectory::new();
    let mut dictionary = metadata();
    dictionary.entry_id_high_water = 1;
    dictionary.sense_id_high_water = 1;
    dictionary.sentence_id_high_water = 1;
    jsonl::write_json(&directory.0.join("metadata.json"), &dictionary).unwrap();
    let original = format!("{ENTRY}\r\n").into_bytes();
    fs::write(directory.0.join("001.jsonl"), &original).unwrap();
    let sentence = ExampleSentence {
        id: ExampleSentenceId::new(1).unwrap(),
        content: UsageExample {
            chinese: "这是测试。".into(),
            english: Some("This is a test.".into()),
            pinyin: Some("zhe4 shi4 ce4 shi4".into()),
            sources: vec![
                serde_json::from_str(
                    r#"{"snapshot_id":1,"record_id":1,"original_text":"Synthetic fixture only"}"#,
                )
                .unwrap(),
            ],
        },
        traditional: Some("這是測試。".into()),
        source_kind: SentenceSourceKind::SourceAttested,
        model_provenance: None,
        review_status: ReviewStatus::Pending,
    };
    let link = EntryExampleSentence {
        entry_id: LexicalEntryId::new(1).unwrap(),
        sentence_id: sentence.id,
        sense_id: Some(SenseId::new(1).unwrap()),
        display_order: 1,
    };
    jsonl::write_records(
        &directory.0.join("example_sentences.jsonl"),
        &[sentence.clone()],
    )
    .unwrap();
    jsonl::write_records(
        &directory.0.join("entry_example_sentences.jsonl"),
        &[link.clone()],
    )
    .unwrap();
    let loaded = editorial::load(&directory.0, None).unwrap();
    assert_eq!(loaded.example_sentences, [sentence]);
    assert_eq!(loaded.entry_example_sentences, [link]);
    let binary = directory.0.join("dictionary.pb");
    editorial::compile(loaded.clone(), &binary, true).unwrap();
    assert_eq!(fs::read(directory.0.join("001.jsonl")).unwrap(), original);
    let exported = directory.0.join("export");
    editorial::export(editorial::read_binary(&binary).unwrap(), &exported).unwrap();
    let reloaded = editorial::load(&exported, None).unwrap();
    assert_eq!(
        zipeek_data_protocol::encode_dictionary(reloaded).unwrap(),
        fs::read(&binary).unwrap()
    );
    assert_eq!(editorial::load(&directory.0, None).unwrap(), loaded);
    assert!(exported.join("example_sentences.jsonl").is_file());
    assert!(exported.join("entry_example_sentences.jsonl").is_file());
}

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!("zipeek-compiler-{}-{unique}", std::process::id()));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn metadata() -> Dictionary {
    serde_json::from_str(include_str!("../data/metadata.json")).unwrap()
}

#[test]
fn surname_glosses_keep_classification_and_origin_when_compiled() {
    let mut dictionary = metadata();
    dictionary.entries =
        include_str!("../../zipeek-db-gen/tests/fixtures/canonical-regression.jsonl")
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
    dictionary.entry_id_high_water = 2854;
    dictionary.sense_id_high_water = 3808;
    let bytes = zipeek_data_protocol::encode_dictionary(dictionary).unwrap();
    let decoded = zipeek_data_protocol::decode_dictionary(&bytes).unwrap();
    let ding = decoded
        .entries
        .iter()
        .find(|entry| entry.id.get() == 1031)
        .unwrap();
    let surname = ding
        .senses
        .iter()
        .find(|sense| sense.id.get() == 1519)
        .unwrap();
    assert_eq!(surname.glosses, ["Ding"]);
    assert!(
        surname
            .category_ids
            .iter()
            .any(|category| category.get() == 242)
    );
    let miura = decoded
        .entries
        .iter()
        .find(|entry| entry.id.get() == 1354)
        .unwrap();
    let surname = miura
        .senses
        .iter()
        .find(|sense| sense.id.get() == 1898)
        .unwrap();
    assert_eq!(surname.glosses, ["Miura"]);
    assert_eq!(surname.definition.as_deref(), Some("Japanese surname."));
    assert!(
        surname
            .category_ids
            .iter()
            .any(|category| category.get() == 243)
    );
    let place = miura
        .senses
        .iter()
        .find(|sense| sense.id.get() == 1899)
        .unwrap();
    assert_eq!(place.glosses, ["Miura (Japanese place name)"]);
    assert!(
        place
            .category_ids
            .iter()
            .all(|category| category.get() != 243)
    );
}

#[test]
fn classification_counts_senses_independently_of_entries_and_source_coverage() {
    let mut dictionary = metadata();
    assert_eq!(
        editorial::classification_audit(&dictionary),
        Default::default()
    );
    let first: LexicalEntry = serde_json::from_str(ENTRY).unwrap();
    let mut reviewed = first.clone();
    reviewed.review_status = ReviewStatus::Reviewed;
    let mut categorized = first.clone();
    categorized.senses.push(first.senses[0].clone());
    categorized.senses[0].category_ids =
        vec![dictionary.categories[0].id, dictionary.categories[1].id];
    categorized.senses[1].category_ids = vec![dictionary.categories[0].id];
    categorized.senses[1].parts_of_speech.clear();
    dictionary.entries = vec![first, reviewed, categorized];
    let audit = editorial::classification_audit(&dictionary);
    assert_eq!(audit.categorized_entries, 1);
    assert_eq!(audit.reviewed_uncategorized_entries, 1);
    assert_eq!(audit.senses, 4);
    assert_eq!(audit.categorized_senses, 2);
    assert_eq!(audit.senses_with_pos, 3);
    assert_eq!(audit.category_frequencies.len(), 2);
    assert_eq!(audit.category_frequencies[&dictionary.categories[0].id], 2);
    assert_eq!(audit.category_frequencies[&dictionary.categories[1].id], 1);
}

#[test]
fn invalid_classifications_fail_before_audit() {
    let mut dictionary = metadata();
    dictionary.entry_id_high_water = 1;
    dictionary.sense_id_high_water = 1;
    dictionary
        .entries
        .push(serde_json::from_str(ENTRY).unwrap());
    let id = dictionary.categories[0].id;
    dictionary.entries[0].senses[0].category_ids = vec![id, id];
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::DuplicateValue("sense.category_ids"))
    );
    let unknown = CategoryId::new(u32::MAX).unwrap();
    dictionary.entries[0].senses[0].category_ids = vec![unknown];
    assert_eq!(
        validate_dictionary(&dictionary),
        Err(ValidationError::UnknownCategory(unknown))
    );
    let invalid_pos = ENTRY.replace("\"noun\"", "\"invented_pos\"");
    assert!(serde_json::from_str::<LexicalEntry>(&invalid_pos).is_err());
}

#[test]
fn jsonl_is_strict_and_preserves_numeric_hsk_and_zero_grammar_id() {
    let path = Path::new("001.jsonl");
    let input = format!("{ENTRY}\r\n{ENTRY}");
    let records = jsonl::parse_records::<LexicalEntry>(path, Cursor::new(input)).unwrap();
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].senses[0].grammar[0].pattern_id.get(), 0);
    let json = serde_json::to_value(&records[0]).unwrap();
    assert_eq!(json["hsk"]["hsk2"].as_u64(), Some(1));
    assert_eq!(json["hsk"]["hsk3"].as_u64(), Some(7));
    assert_eq!(json["kind"].as_str(), Some("word"));
    let invalid = ENTRY.replace("\"kind\":\"word\"", "\"kind\":\"word\",\"typo\":true");
    let input = format!("{ENTRY}\n{invalid}");
    assert!(matches!(
        jsonl::parse_records::<LexicalEntry>(path, Cursor::new(input)),
        Err(CompilerError::JsonLine { line: 2, .. })
    ));
    for invalid in [
        ENTRY.replace("\"hsk2\":1", "\"hsk2\":0"),
        ENTRY.replace("\"id\":1", "\"id\":0"),
        ENTRY.replace("\"pattern_id\":0,", ""),
        ENTRY.replace("\"kind\":\"word\"", "\"kind\":\"unknown\""),
        ENTRY.replace("\"id\":1,", "\"id\":1,\"id\":2,"),
        String::from("\n"),
    ] {
        assert!(matches!(
            jsonl::parse_records::<LexicalEntry>(path, Cursor::new(invalid)),
            Err(CompilerError::JsonLine { line: 1, .. })
        ));
    }
}

#[test]
fn batch_names_are_numeric_and_gaps_are_rejected() {
    let directory = TestDirectory::new();
    fs::write(directory.0.join("002.jsonl"), ENTRY).unwrap();
    assert!(matches!(
        jsonl::numbered_batches(&directory.0),
        Err(CompilerError::BatchGap { expected: 1 })
    ));
    fs::write(directory.0.join("001.jsonl"), ENTRY).unwrap();
    let batches = jsonl::numbered_batches(&directory.0).unwrap();
    assert_eq!(
        batches,
        vec![directory.0.join("001.jsonl"), directory.0.join("002.jsonl")]
    );
    fs::write(directory.0.join("003-copy.jsonl"), ENTRY).unwrap();
    assert!(matches!(
        jsonl::numbered_batches(&directory.0),
        Err(CompilerError::BatchName { .. })
    ));
}

#[test]
fn raw_inventory_count_handles_multiline_csv_and_rejects_duplicate_object_keys() {
    let path = Path::new("fixture");
    assert_eq!(
        sources::count_records(SourceKind::CcCedict, path, b"# header\r\nA\r\n\r\nB\n").unwrap(),
        2
    );
    assert_eq!(
        sources::count_records(
            SourceKind::Proverbs,
            path,
            b"dataset_entry_id,text\r\n1,\"a\nb\"\r\n2,c\r\n"
        )
        .unwrap(),
        2
    );
    assert_eq!(
        sources::count_records(SourceKind::Idioms, path, br#"{"a":{},"b":{}}"#).unwrap(),
        2
    );
    assert!(sources::count_records(SourceKind::Idioms, path, br#"{"a":{},"a":{}}"#).is_err());
    assert_eq!(
        sources::count_records(SourceKind::Hsk, path, br#"[{"a":1},{"b":2}]"#).unwrap(),
        2
    );
    assert!(sources::count_records(SourceKind::Hsk, path, br#"[] {}"#).is_err());
}

#[test]
fn repository_source_counts_and_catalogues_match_metadata() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zipeek-db-gen/data");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let dictionary = editorial::load(&directory, Some(&root)).unwrap();
    assert_eq!(
        dictionary
            .source_snapshots
            .iter()
            .map(|source| source.record_count)
            .sum::<u32>(),
        170_408
    );
    sources::verify_sources(&root, &dictionary).unwrap();
}

#[test]
fn repository_vocabulary_hash_matches_compiled_metadata() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zipeek-db-gen/data");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let dictionary: Dictionary = jsonl::read_json(&directory.join("metadata.json")).unwrap();
    let bytes = fs::read(root.join("categories.csv")).unwrap();
    let mut digest = String::new();
    for byte in Sha256::digest(bytes) {
        write!(&mut digest, "{byte:02x}").unwrap();
    }
    assert_eq!(digest, dictionary.category_catalogue_sha256);
}

#[test]
fn source_verification_ignores_checksum_mismatches_but_rejects_count_mismatches() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zipeek-db-gen/data");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut dictionary = editorial::load(&directory, None).unwrap();
    dictionary.category_catalogue_sha256 = "0".repeat(64);
    dictionary.grammar_catalogue_sha256 = "0".repeat(64);
    for snapshot in &mut dictionary.source_snapshots {
        snapshot.sha256 = "0".repeat(64);
    }
    sources::verify_sources(&root, &dictionary).unwrap();
    dictionary.source_snapshots[0].record_count += 1;
    assert!(matches!(
        sources::verify_sources(&root, &dictionary),
        Err(CompilerError::RecordCount { .. })
    ));
}

#[test]
fn compile_replaces_existing_artifact_and_export_refuses_existing_directory() {
    let directory = TestDirectory::new();
    let editorial_dir = directory.0.join("editorial");
    fs::create_dir(&editorial_dir).unwrap();
    let mut dictionary = metadata();
    dictionary.entry_id_high_water = 1;
    dictionary.sense_id_high_water = 1;
    jsonl::write_json(&editorial_dir.join("metadata.json"), &dictionary).unwrap();
    fs::write(editorial_dir.join("001.jsonl"), format!("{ENTRY}\n")).unwrap();
    let dictionary = editorial::load(&editorial_dir, None).unwrap();
    let first = directory.0.join("first.pb");
    assert!(matches!(
        editorial::compile(dictionary.clone(), &first, false),
        Err(CompilerError::PublicationBlocked)
    ));
    assert!(!first.exists());
    editorial::compile(dictionary.clone(), &first, true).unwrap();
    let expected = fs::read(&first).unwrap();
    fs::OpenOptions::new()
        .write(true)
        .open(&first)
        .unwrap()
        .set_modified(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
        .unwrap();
    let modified = fs::metadata(&first).unwrap().modified().unwrap();
    editorial::compile(dictionary.clone(), &first, true).unwrap();
    assert_eq!(fs::metadata(&first).unwrap().modified().unwrap(), modified);
    assert_eq!(fs::read(&first).unwrap(), expected);
    fs::write(&first, b"old artifact").unwrap();
    editorial::compile(dictionary.clone(), &first, true).unwrap();
    assert!(matches!(
        editorial::compile(dictionary.clone(), &first, false),
        Err(CompilerError::PublicationBlocked)
    ));
    assert_eq!(fs::read(&first).unwrap(), expected);
    let exported = directory.0.join("exported");
    editorial::export(editorial::read_binary(&first).unwrap(), &exported).unwrap();
    assert_eq!(editorial::load(&exported, None).unwrap(), dictionary);
    let second = directory.0.join("second.pb");
    editorial::compile(editorial::load(&exported, None).unwrap(), &second, true).unwrap();
    assert_eq!(fs::read(&second).unwrap(), expected);
    assert!(editorial::export(dictionary, &exported).is_err());
}

#[test]
fn oversized_lexical_batch_is_rejected() {
    let directory = TestDirectory::new();
    jsonl::write_json(&directory.0.join("metadata.json"), &metadata()).unwrap();
    fs::write(
        directory.0.join("001.jsonl"),
        format!("{ENTRY}\n").repeat(editorial::BATCH_SIZE + 1),
    )
    .unwrap();
    assert!(matches!(
        editorial::load(&directory.0, None),
        Err(CompilerError::BatchTooLarge {
            limit: editorial::BATCH_SIZE,
            ..
        })
    ));
}

#[test]
fn binary_replace_failure_preserves_destination_directory_and_cleans_temporary_file() {
    let directory = TestDirectory::new();
    let destination = directory.0.join("existing");
    fs::create_dir(&destination).unwrap();
    fs::write(destination.join("sentinel"), b"preserve").unwrap();
    assert!(jsonl::replace_binary(&destination, b"replacement").is_err());
    assert_eq!(fs::read(destination.join("sentinel")).unwrap(), b"preserve");
    assert_eq!(fs::read_dir(&directory.0).unwrap().count(), 1);
}

#[test]
fn visual_sidecars_preserve_fingerprints_and_pending_review_across_jsonl_and_protobuf() {
    let directory = TestDirectory::new();
    let mut dictionary = metadata();
    dictionary.entry_id_high_water = 1;
    dictionary.sense_id_high_water = 1;
    dictionary.entries = vec![serde_json::from_str(ENTRY).unwrap()];
    let registry = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/visual");
    let mut dataset = visual::read_dataset(&registry).unwrap();
    assert_eq!(sha256_hex(&dataset.definition_bytes()), dataset.methodology.definition_sha256);
    let entry = &dictionary.entries[0];
    let sense_id = entry.senses[0].id;
    let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation).unwrap();
    let draft = VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "Synthetic fixture only".into(),
        representations: vec![
            VisualDraft {
                representation_kind: RepresentationKind::Scene,
                interpretation: VisualInterpretation::Contextual,
                visual_subject: "A student completing a test".into(),
                existing_family_ids: Vec::new(),
                proposed_families: vec![VisualFamilyDraft {
                    label: "Testing activity".into(),
                    definition: "Scenes of people completing tests".into(),
                }],
                rationale: "Illustrates testing in a classroom".into(),
            },
            VisualDraft {
                representation_kind: RepresentationKind::Scene,
                interpretation: VisualInterpretation::Contextual,
                visual_subject: "A technician testing a device".into(),
                existing_family_ids: Vec::new(),
                proposed_families: Vec::new(),
                rationale: "Illustrates a technical testing context".into(),
            },
        ],
    };
    let proposal = VisualProposal {
        entry_id: entry.id,
        sense_id,
        input_sha256: sha256_hex(&input.fingerprint_bytes()),
        proposal_sha256: sha256_hex(&serde_json::to_vec(&draft).unwrap()),
        model_provenance: ModelProvenance { provider: "fixture".into(), model: "fixture-model".into() },
        draft,
    };
    dataset.apply_proposal(entry, &proposal, sha256_hex, normalize_pronunciation).unwrap();
    dictionary.visual = Some(dataset);
    let canonical = directory.0.join("canonical");
    editorial::export(dictionary.clone(), &canonical).unwrap();
    let loaded = editorial::load(&canonical, None).unwrap();
    let binary = directory.0.join("dictionary.pb");
    editorial::compile(loaded.clone(), &binary, true).unwrap();
    let decoded = editorial::read_binary(&binary).unwrap();
    assert_eq!(decoded, loaded);
    assert_eq!(decoded.visual.as_ref().unwrap().assessments[0].review_status, ReviewStatus::Pending);
    let mut changed = decoded.clone();
    changed.entries[0].senses[0].definition = Some("Changed meaning".into());
    assert!(visual::verify(&changed).is_err());
    assert_eq!(visual::invalidate_changed(&mut changed).unwrap(), vec![sense_id]);
    assert!(changed.visual.as_ref().unwrap().assessments.is_empty());
    assert_eq!(changed.visual.as_ref().unwrap().representations.len(), 2);
    assert_eq!(editorial::load(&canonical, None).unwrap(), loaded);
}

fn visual_test_proposal(dataset: &VisualDataset, entry: &LexicalEntry, draft: VisualAssessmentDraft) -> VisualProposal {
    let sense_id = entry.senses[0].id;
    let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation).unwrap();
    VisualProposal {
        entry_id: entry.id,
        sense_id,
        input_sha256: sha256_hex(&input.fingerprint_bytes()),
        proposal_sha256: sha256_hex(&serde_json::to_vec(&draft).unwrap()),
        model_provenance: ModelProvenance { provider: "fixture".into(), model: "fixture-model".into() },
        draft,
    }
}

#[test]
fn visual_registry_grows_and_reuses_subjects_without_invalidating_other_senses() {
    let registry = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/visual");
    let mut dataset = visual::read_dataset(&registry).unwrap();
    assert!(dataset.families.is_empty());
    assert!(dataset.representations.is_empty());
    let definition = dataset.definition_bytes();
    let mut first: LexicalEntry = serde_json::from_str(ENTRY).unwrap();
    first.senses[0].glosses = vec!["domestic dog".into()];
    let mut second = first.clone();
    second.id = LexicalEntryId::new(2).unwrap();
    second.senses[0].id = SenseId::new(2).unwrap();
    second.senses[0].glosses = vec!["dog in a contextual illustration".into()];
    let mut third = second.clone();
    third.id = LexicalEntryId::new(3).unwrap();
    third.senses[0].id = SenseId::new(3).unwrap();
    let family = VisualFamilyDraft {
        label: "Domestic dog".into(),
        definition: "Visually confusable domestic dog depictions".into(),
    };
    let shared = VisualDraft {
        representation_kind: RepresentationKind::Object,
        interpretation: VisualInterpretation::Standalone,
        visual_subject: "An adult domestic dog".into(),
        existing_family_ids: Vec::new(),
        proposed_families: vec![family.clone()],
        rationale: "A recognizable domestic dog".into(),
    };
    let mut alternative = shared.clone();
    alternative.visual_subject = "A domestic dog resting on grass".into();
    alternative.proposed_families.push(VisualFamilyDraft {
        label: "Resting animals".into(),
        definition: "Visually confusable resting animal poses".into(),
    });
    let draft = VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "Two distinct depictions".into(),
        representations: vec![shared.clone(), alternative],
    };
    let proposal = visual_test_proposal(&dataset, &first, draft);
    dataset.apply_proposal(&first, &proposal, sha256_hex, normalize_pronunciation).unwrap();
    assert_eq!(dataset.families.len(), 2);
    assert_eq!(dataset.representations.len(), 2);
    assert_eq!(dataset.assessments[0].representations.len(), 2);
    let shared_id = dataset.assessments[0].representations[0].representation_id.clone();
    let family_id = dataset.representations.iter()
        .find(|record| record.representation_id == shared_id).unwrap().family_ids[0].clone();
    let mut reused = shared.clone();
    reused.interpretation = VisualInterpretation::Contextual;
    reused.proposed_families.clear();
    reused.existing_family_ids = vec![family_id];
    let draft = VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "The existing depiction is appropriate in context".into(),
        representations: vec![reused],
    };
    let input = VisualInput::from_entry(&second, second.senses[0].id, &dataset.methodology, normalize_pronunciation).unwrap();
    let discovery = dataset.discover(&input).unwrap();
    discovery.validate_references(&draft).unwrap();
    let proposal = visual_test_proposal(&dataset, &second, draft);
    dataset.apply_proposal(&second, &proposal, sha256_hex, normalize_pronunciation).unwrap();
    assert_eq!(dataset.representations.len(), 2);
    assert_eq!(dataset.assessments[1].representations[0].representation_id, shared_id);
    assert_eq!(dataset.assessments[0].representations[0].interpretation, VisualInterpretation::Standalone);
    assert_eq!(dataset.assessments[1].representations[0].interpretation, VisualInterpretation::Contextual);
    assert_eq!(dataset.definition_bytes(), definition);
    dataset.verify_fingerprints(&[first, second], sha256_hex, normalize_pronunciation).unwrap();

    let before = dataset.clone();
    let mut conflicting = shared;
    conflicting.proposed_families[0].label = "domestic DOG".into();
    conflicting.proposed_families[0].definition = "Unrelated content".into();
    let proposal = visual_test_proposal(&dataset, &third, VisualAssessmentDraft {
        outcome: VisualAssessmentOutcome::Representable,
        rationale: "Conflicting family definition".into(),
        representations: vec![conflicting],
    });
    assert!(dataset.apply_proposal(&third, &proposal, sha256_hex, normalize_pronunciation).is_err());
    assert_eq!(dataset, before);
}
