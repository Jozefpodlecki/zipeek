use serde::{Deserialize, Serialize};

use crate::{Provider, SourceError};

const MAX_EVIDENCE_BYTES: usize = 24 * 1024;
const MAX_ENTRIES: usize = 12;
const MAX_TEXT_CHARS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupOrigin {
    LocalIndex,
    Cache,
    Remote,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Evidence {
    pub provider: Provider,
    pub query: String,
    pub origin: LookupOrigin,
    pub source_sha256: Option<String>,
    pub fetched_at_unix_seconds: Option<u64>,
    pub entries: Vec<EvidenceEntry>,
    pub truncated: bool,
}

impl Evidence {
    pub fn new(provider: Provider, query: &str, origin: LookupOrigin) -> Self {
        Self {
            provider,
            query: query.to_owned(),
            origin,
            source_sha256: None,
            fetched_at_unix_seconds: None,
            entries: Vec::new(),
            truncated: false,
        }
    }

    pub fn push(&mut self, entry: EvidenceEntry) -> Result<bool, SourceError> {
        if self.entries.len() >= MAX_ENTRIES {
            self.truncated = true;
            return Ok(false);
        }
        self.entries.push(entry);
        if serde_json::to_vec(self)?.len() > MAX_EVIDENCE_BYTES {
            self.entries.pop();
            self.truncated = true;
            return Ok(false);
        }
        Ok(true)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EvidenceEntry {
    Baidu(BaiduEvidence),
    Kaikki(KaikkiEvidence),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BaiduEvidence {
    BasicSense {
        word: String,
        pinyin: Option<String>,
        pronunciation_index: usize,
        sense_index: usize,
        definition_zh: String,
        parts_of_speech_zh: Vec<String>,
        syntactic_functions_zh: Vec<String>,
        synonyms: Vec<String>,
        antonyms: Vec<String>,
        collocations: Vec<String>,
        examples: Vec<String>,
        headword_modifiers: Vec<String>,
    },
    PronunciationDetail {
        word: String,
        pinyin: Option<String>,
        pronunciation_index: usize,
        definition_zh: String,
        citations: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatchKind {
    Headword,
    OrthographicCandidate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LanguageScope {
    ExplicitMandarin,
    UnqualifiedMandarinCandidate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingEvidence {
    pub pinyin: String,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RelationEvidence {
    pub word: String,
    pub roman: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExampleEvidence {
    pub text: String,
    pub english: Option<String>,
    pub roman: Option<String>,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KaikkiSenseEvidence {
    pub id: Option<String>,
    pub language_scope: LanguageScope,
    pub glosses: Vec<String>,
    #[serde(default)]
    pub raw_glosses: Vec<String>,
    pub tags: Vec<String>,
    pub topics: Vec<String>,
    #[serde(default)]
    pub synonyms: Vec<RelationEvidence>,
    #[serde(default)]
    pub antonyms: Vec<RelationEvidence>,
    #[serde(default)]
    pub examples: Vec<ExampleEvidence>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KaikkiEvidence {
    pub word: String,
    pub match_kind: MatchKind,
    pub lang_code: String,
    pub pos: Option<String>,
    pub source_byte_offset: u64,
    pub readings: Vec<ReadingEvidence>,
    pub senses: Vec<KaikkiSenseEvidence>,
    pub projection_truncated: bool,
}

pub fn bounded_text(value: &str) -> String {
    value.chars().take(MAX_TEXT_CHARS).collect()
}

pub fn bounded_optional(value: Option<&str>) -> Option<String> {
    value.map(bounded_text)
}

pub fn bounded_strings(values: &[String], limit: usize) -> Vec<String> {
    values
        .iter()
        .take(limit)
        .map(|value| bounded_text(value))
        .collect()
}
