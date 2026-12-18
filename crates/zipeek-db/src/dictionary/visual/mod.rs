mod sql;

pub use sql::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;
use zipeek_data_protocol::*;
use zipeek_data_protocol::visual::*;

pub const VISUAL_FAMILY_SEARCH_LIMIT: usize = 24;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualRepresentationDetails {
    pub association: VisualAssessmentRepresentation,
    pub representation: VisualRepresentation,
    pub families: Vec<VisualFamily>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualAssessmentDetails {
    pub methodology_id: String,
    pub version: u32,
    pub entry_id: LexicalEntryId,
    pub sense_id: SenseId,
    pub outcome: VisualAssessmentOutcome,
    pub rationale: String,
    pub input_sha256: String,
    pub input_current: bool,
    pub provenance: VisualProvenance,
    pub review_status: ReviewStatus,
    pub representations: Vec<VisualRepresentationDetails>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VisualCoverage {
    pub sense_targets: u64,
    pub current_pending: u64,
    pub current_reviewed: u64,
    pub stale: u64,
    pub missing: u64,
    pub reviewed_representation_links: u64,
    pub current_representable: u64,
    pub current_not_representable: u64,
    pub stale_reviewed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("Visual family search requires 1–200 characters")]
pub struct VisualFamilySearchError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VisualFamilySearch(String);

impl VisualFamilySearch {
    pub fn new(query: &str) -> Result<Self, VisualFamilySearchError> {
        let query = query.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
        if query.is_empty() || query.chars().count() > 200 {
            return Err(VisualFamilySearchError);
        }
        Ok(Self(query))
    }

    pub fn text(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Deserialize)]
pub struct VisualPayloadRow {
    payload: String,
}

pub fn decode_visual_rows<T: DeserializeOwned>(rows: Vec<VisualPayloadRow>) -> Result<Vec<T>, serde_json::Error> {
    rows.into_iter().map(|row| serde_json::from_str(&row.payload)).collect()
}
