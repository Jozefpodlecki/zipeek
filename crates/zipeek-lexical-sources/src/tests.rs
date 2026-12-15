use std::env;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{
    EvidenceEntry, IndexStatus, LanguageScope, LexicalSources, LookupOrigin,
    LookupRequest, MatchKind, Provider, SourceConfig, SourceError,
};
use serde::Serialize;

static NEXT: AtomicU64 = AtomicU64::new(0);

pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new() -> Self {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "zipeek-lexical-sources-{}-{nonce}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn records() -> Vec<String> {
    include_str!("../tests/fixtures/kaikki-records.jsonl")
        .lines()
        .map(str::to_owned)
        .collect()
}

fn write_records(path: &Path, entries: &[String]) {
    fs::write(path, entries.join("\r\n")).unwrap();
}

fn service(root: &Scratch, file: &Path) -> LexicalSources {
    LexicalSources::new(SourceConfig {
        cache_dir: root.path().join("cache"),
        kaikki_path: Some(file.to_owned()),
        taiwan_mandarin_enabled: false,
        shufa_enabled: false,
    })
}

async fn lookup(sources: &LexicalSources, query: &str) -> Result<crate::Evidence, SourceError> {
    sources
        .lookup(LookupRequest {
            provider: Provider::Kaikki,
            query: query.into(),
        })
        .await
}

#[tokio::test]
async fn builds_reuses_and_seeks_exact_written_forms() {
    let root = Scratch::new();
    let file = root.path().join("data.jsonl");
    write_records(&file, &records());
    let sources = service(&root, &file);
    assert!(matches!(
        sources.status().await.unwrap().kaikki,
        IndexStatus::Unindexed { .. }
    ));
    assert!(matches!(
        lookup(&sources, "动机").await,
        Err(SourceError::MissingIndex)
    ));
    let manifest = sources.prepare_kaikki().await.unwrap();
    assert_eq!(manifest.records, 5);
    assert_eq!(manifest.indexed_records, 4);
    assert_eq!(manifest.pointers, 5);
    assert_eq!(manifest.alias_pointers, 1);
    assert_eq!(manifest.index_bytes, 100);
    let reopened = service(&root, &file);
    assert_eq!(
        reopened.prepare_kaikki().await.unwrap().source_sha256,
        manifest.source_sha256
    );
    assert!(matches!(
        reopened.status().await.unwrap().kaikki,
        IndexStatus::Ready { .. }
    ));
    let simplified = lookup(&reopened, "动机").await.unwrap();
    assert_eq!(simplified.origin, LookupOrigin::LocalIndex);
    assert_eq!(
        simplified.source_sha256.as_deref(),
        Some(manifest.source_sha256.as_str())
    );
    assert_eq!(simplified.entries.len(), 1);
    let EvidenceEntry::Kaikki(entry) = &simplified.entries[0] else {
        panic!("expected Kaikki evidence")
    };
    assert_eq!(entry.word, "動機");
    assert_eq!(entry.match_kind, MatchKind::OrthographicCandidate);
    assert_eq!(entry.senses.len(), 1);
    assert_eq!(
        entry.senses[0].language_scope,
        LanguageScope::UnqualifiedMandarinCandidate
    );
    assert_eq!(entry.senses[0].synonyms.len(), 1);
    assert_eq!(entry.readings.len(), 1);
    let bytes = serde_json::to_vec(&simplified).unwrap();
    let roundtrip: crate::Evidence = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&roundtrip).unwrap(), bytes);
    assert_eq!(lookup(&reopened, "動機").await.unwrap().entries.len(), 2);
    assert!(lookup(&reopened, "粗粕").await.unwrap().entries.is_empty());
    assert!(lookup(&reopened, "其他").await.unwrap().entries.is_empty());
    assert!(
        lookup(&reopened, "missing")
            .await
            .unwrap()
            .entries
            .is_empty()
    );
}

#[tokio::test]
async fn changed_source_requires_a_new_index_and_never_rewrites_data() {
    let root = Scratch::new();
    let file = root.path().join("data.jsonl");
    write_records(&file, &records());
    let sources = service(&root, &file);
    let first = sources.prepare_kaikki().await.unwrap();
    let mut next = records();
    next.push(
        r#"{"word":"新","lang_code":"cmn","pos":"adj","senses":[{"glosses":["new"]}]}"#.into(),
    );
    write_records(&file, &next);
    let original = fs::read(&file).unwrap();
    assert!(matches!(
        lookup(&sources, "新").await,
        Err(SourceError::MissingIndex)
    ));
    let second = sources.prepare_kaikki().await.unwrap();
    assert_ne!(first.source_sha256, second.source_sha256);
    assert_eq!(lookup(&sources, "新").await.unwrap().entries.len(), 1);
    assert_eq!(fs::read(&file).unwrap(), original);
}

#[tokio::test]
async fn incomplete_input_is_not_published_and_missing_sources_are_optional() {
    let root = Scratch::new();
    let file = root.path().join("data.jsonl");
    let sources = service(&root, &file);
    assert!(matches!(
        sources.status().await.unwrap().kaikki,
        IndexStatus::Unavailable
    ));
    assert!(matches!(
        sources.prepare_kaikki().await,
        Err(SourceError::MissingSource)
    ));
    fs::write(&file, b"{invalid json}\n").unwrap();
    assert!(sources.prepare_kaikki().await.is_err());
    assert!(matches!(
        sources.status().await.unwrap().kaikki,
        IndexStatus::Unindexed { .. }
    ));
    let cache = root.path().join("cache/kaikki");
    assert!(
        fs::read_dir(cache)
            .unwrap()
            .all(|entry| !entry.unwrap().file_type().unwrap().is_dir())
    );
    assert!(matches!(
        lookup(&sources, "\n").await,
        Err(SourceError::InvalidQuery)
    ));
    assert!(matches!(
        lookup(&sources, &"字".repeat(129)).await,
        Err(SourceError::InvalidQuery)
    ));
}

#[test]
fn existing_ai_registry_accepts_read_only_tool_contract() {
    let root = Scratch::new();
    let sources = service(&root, &root.path().join("data.jsonl"));
    let mut registry = zipeek_ai_tools::ToolRegistry::default();
    crate::register_lookup_tool(&mut registry, sources).unwrap();
    assert_eq!(
        registry.definitions()[0].function.name,
        "lookup_lexical_source"
    );
}

#[tokio::test]
async fn oversized_optional_fields_do_not_hide_a_core_meaning() {
    let root = Scratch::new();
    let file = root.path().join("data.jsonl");
    #[derive(Serialize)]
    struct Example<'a> {
        text: &'a str,
        english: &'a str,
        roman: &'a str,
    }
    #[derive(Serialize)]
    struct Sense<'a> {
        glosses: [&'static str; 1],
        examples: &'a [Example<'a>],
    }
    #[derive(Serialize)]
    struct Record<'a> {
        word: &'static str,
        lang_code: &'static str,
        pos: &'static str,
        senses: Vec<Sense<'a>>,
    }
    let long = "例".repeat(512);
    let examples: Vec<_> = (0..3)
        .map(|_| Example {
            text: &long,
            english: &long,
            roman: &long,
        })
        .collect();
    let record = Record {
        word: "例",
        lang_code: "cmn",
        pos: "noun",
        senses: (0..8)
            .map(|_| Sense {
                glosses: ["meaning"],
                examples: &examples,
            })
            .collect(),
    };
    write_records(&file, &[serde_json::to_string(&record).unwrap()]);
    let sources = service(&root, &file);
    sources.prepare_kaikki().await.unwrap();
    let evidence = lookup(&sources, "例").await.unwrap();
    assert_eq!(evidence.entries.len(), 1);
    assert!(evidence.truncated);
    let EvidenceEntry::Kaikki(entry) = &evidence.entries[0] else {
        panic!("expected Kaikki evidence")
    };
    assert_eq!(entry.senses[0].glosses, ["meaning"]);
    assert!(serde_json::to_vec(&evidence).unwrap().len() <= 24 * 1024);
}
