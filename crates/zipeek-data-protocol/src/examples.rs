use crate::{ExampleSentenceId, LexicalEntryId, ReviewStatus, SenseId, UsageExample};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum SentenceSourceKind {
    SourceAttested = 1,
    AiGenerated = 2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelProvenance {
    pub provider: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExampleSentence {
    pub id: ExampleSentenceId,
    pub content: UsageExample,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traditional: Option<String>,
    pub source_kind: SentenceSourceKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_provenance: Option<ModelProvenance>,
    pub review_status: ReviewStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EntryExampleSentence {
    pub entry_id: LexicalEntryId,
    pub sentence_id: ExampleSentenceId,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sense_id: Option<SenseId>,
    pub display_order: u32,
}
