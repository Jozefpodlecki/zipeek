use std::{fs, io::Cursor, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};

use zipeek_data_protocol::{Dictionary, LexicalEntry, SourceKind};

use crate::{editorial, error::CompilerError, jsonl, sources};

const ENTRY: &str = r#"{"id":1,"simplified":"测试","traditional":"測試","pinyin":"ce4 shi4","kind":"word","hsk":{"hsk2":1,"hsk3":7},"senses":[{"id":1,"glosses":["synthetic fixture"],"parts_of_speech":["noun"],"grammar":[{"pattern_id":0,"role":"fixed_component"}]}],"sources":[{"snapshot_id":1,"record_id":1}],"review_status":"pending"}"#;

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new() -> Self {
        let unique = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("zipeek-compiler-{}-{unique}", std::process::id()));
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
    assert!(matches!(jsonl::parse_records::<LexicalEntry>(path, Cursor::new(input)), Err(CompilerError::JsonLine { line: 2, .. })));
    for invalid in [
        ENTRY.replace("\"hsk2\":1", "\"hsk2\":0"),
        ENTRY.replace("\"id\":1", "\"id\":0"),
        ENTRY.replace("\"pattern_id\":0,", ""),
        ENTRY.replace("\"kind\":\"word\"", "\"kind\":\"unknown\""),
        ENTRY.replace("\"id\":1,", "\"id\":1,\"id\":2,"),
        String::from("\n"),
    ] {
        assert!(matches!(jsonl::parse_records::<LexicalEntry>(path, Cursor::new(invalid)), Err(CompilerError::JsonLine { line: 1, .. })));
    }
}

#[test]
fn batch_names_are_numeric_and_gaps_are_rejected() {
    let directory = TestDirectory::new();
    fs::write(directory.0.join("002.jsonl"), ENTRY).unwrap();
    assert!(matches!(jsonl::numbered_batches(&directory.0), Err(CompilerError::BatchGap { expected: 1 })));
    fs::write(directory.0.join("001.jsonl"), ENTRY).unwrap();
    let batches = jsonl::numbered_batches(&directory.0).unwrap();
    assert_eq!(batches, vec![directory.0.join("001.jsonl"), directory.0.join("002.jsonl")]);
    fs::write(directory.0.join("003-copy.jsonl"), ENTRY).unwrap();
    assert!(matches!(jsonl::numbered_batches(&directory.0), Err(CompilerError::BatchName { .. })));
}

#[test]
fn raw_inventory_count_handles_multiline_csv_and_rejects_duplicate_object_keys() {
    let path = Path::new("fixture");
    assert_eq!(sources::count_records(SourceKind::CcCedict, path, b"# header\r\nA\r\n\r\nB\n").unwrap(), 2);
    assert_eq!(sources::count_records(SourceKind::Proverbs, path, b"dataset_entry_id,text\r\n1,\"a\nb\"\r\n2,c\r\n").unwrap(), 2);
    assert_eq!(sources::count_records(SourceKind::Idioms, path, br#"{"a":{},"b":{}}"#).unwrap(), 2);
    assert!(sources::count_records(SourceKind::Idioms, path, br#"{"a":{},"a":{}}"#).is_err());
    assert_eq!(sources::count_records(SourceKind::Hsk, path, br#"[{"a":1},{"b":2}]"#).unwrap(), 2);
    assert!(sources::count_records(SourceKind::Hsk, path, br#"[] {}"#).is_err());
}

#[test]
fn pinned_repository_sources_match_metadata() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../zipeek-db-gen/data");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data");
    let dictionary = editorial::load(&directory, Some(&root)).unwrap();
    assert_eq!(dictionary.source_snapshots.iter().map(|source| source.record_count).sum::<u32>(), 370_031);
    sources::verify_sources(&root, &dictionary).unwrap();
}

#[test]
fn compile_export_and_recompile_are_byte_identical_and_do_not_overwrite() {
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
    assert!(matches!(editorial::compile(dictionary.clone(), &first, false), Err(CompilerError::PublicationBlocked)));
    assert!(!first.exists());
    editorial::compile(dictionary.clone(), &first, true).unwrap();
    let expected = fs::read(&first).unwrap();
    assert!(editorial::compile(dictionary.clone(), &first, true).is_err());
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
    fs::write(directory.0.join("001.jsonl"), format!("{ENTRY}\n").repeat(1_001)).unwrap();
    assert!(matches!(editorial::load(&directory.0, None), Err(CompilerError::BatchTooLarge { limit: 1_000, .. })));
}
