use serde::{Deserialize, Serialize};
use zipeek_data_protocol::ReviewStatus;

pub use zipeek_data_protocol::difficulty::{
    AssessmentMethod, DifficultyMetricDrafts, DifficultyTarget, VocabularyDifficultyContext,
    VOCABULARY_DIFFICULTY_CONTRACT, validate_subjective_drafts,
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DifficultyResearch {
    pub context: VocabularyDifficultyContext,
    pub input_sha256: String,
    pub existing: Option<DifficultyAssessmentDetails>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DifficultyAssessmentDetails {
    pub framework_id: String,
    pub version: u32,
    pub input_sha256: Option<String>,
    pub input_current: bool,
    pub review_status: ReviewStatus,
    pub model_provider: Option<String>,
    pub model_name: Option<String>,
    pub assessed_weight: u8,
    pub score_hundredths: Option<u16>,
    pub level: Option<u8>,
    pub metrics: Vec<DifficultyMetricDetails>,
}

impl DifficultyAssessmentDetails {
    pub fn reviewed(&self) -> bool {
        self.review_status == ReviewStatus::Reviewed
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DifficultyMetricDetails {
    pub metric_id: String,
    pub score: Option<u8>,
    pub rationale: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VocabularyDifficultyCoverage {
    pub entry_targets: u64,
    pub sense_targets: u64,
    pub current_pending: u64,
    pub current_reviewed: u64,
    pub stale_or_unbound: u64,
    pub missing: u64,
    pub current_sense_visual: u64,
    pub reviewed_sense_visual: u64,
}
