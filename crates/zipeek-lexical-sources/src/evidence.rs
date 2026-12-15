use serde::{Deserialize, Serialize};

use crate::{Provider, SourceError};

const MAX_EVIDENCE_BYTES: usize = 24 * 1024;
const MAX_ENTRIES: usize = 12;
const MAX_TEXT_CHARS: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LookupOrigin {
    LocalIndex,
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
    Remote(RemoteEvidence),
    Kaikki(KaikkiEvidence),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RemoteEvidence {
    pub word: String,
    pub traditional: Option<String>,
    pub pinyin: Option<String>,
    pub readings: Vec<ReadingEvidence>,
    pub zhuyin: Option<String>,
    pub definition: Option<String>,
    pub definition_origin: DefinitionOrigin,
    pub parts_of_speech: Vec<String>,
    pub pos_label: Option<String>,
    pub stable_key: Option<String>,
    pub taiwan_rank: Option<u64>,
    pub tocfl_level: Option<u32>,
    pub tocfl_level_name: Option<String>,
    pub tocfl_level_slug: Option<String>,
    pub curricula: Vec<CurriculumEvidence>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionOrigin {
    AiGenerated,
    CcCedictDerived,
}

impl DefinitionOrigin {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AiGenerated => "ai_generated",
            Self::CcCedictDerived => "cc_cedict_derived",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurriculumEvidence {
    pub code: String,
    pub name: String,
    pub levels: Vec<CurriculumLevel>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CurriculumLevel {
    pub start: u32,
    pub end: u32,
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
