mod dataset;
mod discovery;
mod input;
mod proposal;

pub use discovery::*;
pub use input::VisualInput;
pub use proposal::*;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::{LexicalEntryId, ModelProvenance, ReviewStatus, SenseId};

pub const VISUAL_METHODOLOGY_ID: &str = "zipeek-visual-representation";
pub const VISUAL_METHODOLOGY_VERSION: u32 = 3;
pub const VISUAL_INPUT_CONTRACT: &str = "zipeek-visual-input-v3";
pub const MAX_VISUAL_SUBJECT_CHARS: usize = 240;
pub const MAX_VISUAL_RATIONALE_CHARS: usize = 400;
pub const MAX_VISUAL_FAMILIES: usize = 16;
pub const MAX_VISUAL_REPRESENTATIONS: usize = 5;
pub const MAX_FAMILY_LABEL_CHARS: usize = 100;
pub const MAX_FAMILY_DEFINITION_CHARS: usize = 1000;
pub const MAX_FAMILY_ALIASES: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum RepresentationKind {
    Object = 1,
    Action = 2,
    Attribute = 3,
    Scene = 4,
    Metaphor = 5,
}

impl RepresentationKind {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Object => "object",
            Self::Action => "action",
            Self::Attribute => "attribute",
            Self::Scene => "scene",
            Self::Metaphor => "metaphor",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum VisualInterpretation {
    Standalone = 1,
    Contextual = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum VisualAssessmentOutcome {
    Representable = 1,
    NotRepresentable = 2,
}

impl VisualAssessmentOutcome {
    pub const fn accepts_count(self, count: usize) -> bool {
        match self {
            Self::Representable => count > 0,
            Self::NotRepresentable => count == 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[repr(i32)]
#[serde(rename_all = "snake_case")]
pub enum VisualOrigin {
    Editorial = 1,
    AiAssisted = 2,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualProvenance {
    pub origin: VisualOrigin,
    pub model_provenance: Option<ModelProvenance>,
    pub proposal_sha256: Option<String>,
}

impl VisualProvenance {
    pub fn ai(model: ModelProvenance, proposal_sha256: String) -> Self {
        Self {
            origin: VisualOrigin::AiAssisted,
            model_provenance: Some(model),
            proposal_sha256: Some(proposal_sha256),
        }
    }

    pub fn validate(&self) -> Result<(), VisualError> {
        let valid = match self.origin {
            VisualOrigin::Editorial => {
                self.model_provenance.is_none() && self.proposal_sha256.is_none()
            }
            VisualOrigin::AiAssisted => {
                self.model_provenance.as_ref().is_some_and(|model| {
                    canonical_text(&model.provider, 256)
                        && canonical_text(&model.model, 256)
                        && model.provider.len() <= 256
                        && model.model.len() <= 256
                }) && self.proposal_sha256.as_deref().is_some_and(checksum)
            }
        };
        if !valid {
            return Err(VisualError::Representation("invalid model provenance"));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualKindDefinition {
    pub kind: RepresentationKind,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualMethodology {
    pub methodology_id: String,
    pub version: u32,
    pub description: String,
    pub classifications: Vec<VisualKindDefinition>,
    pub max_subject_chars: u32,
    pub max_rationale_chars: u32,
    pub max_family_memberships: u32,
    pub max_representations: u32,
    pub fingerprint_contract: String,
    pub definition_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualFamily {
    pub family_id: String,
    pub label: String,
    pub definition: String,
    pub aliases: Vec<String>,
    pub provenance: VisualProvenance,
    pub review_status: ReviewStatus,
}

impl VisualFamily {
    pub fn normalized_label(label: &str) -> String {
        normalized_label(label)
    }

    pub fn identity_bytes(label: &str) -> Vec<u8> {
        format!("zipeek-visual-family-v2\n{}", normalized_label(label)).into_bytes()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualRepresentation {
    pub representation_id: String,
    pub representation_kind: RepresentationKind,
    pub visual_subject: String,
    pub family_ids: Vec<String>,
    pub provenance: VisualProvenance,
    pub review_status: ReviewStatus,
}

impl VisualRepresentation {
    pub fn identity_bytes(kind: RepresentationKind, subject: &str) -> Vec<u8> {
        format!("zipeek-visual-subject-v2\n{}\n{subject}", kind.code()).into_bytes()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualAssessmentRepresentation {
    pub representation_id: String,
    pub interpretation: VisualInterpretation,
    pub rationale: String,
    pub rank: u32,
    pub review_status: ReviewStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualAssessment {
    pub methodology_id: String,
    pub version: u32,
    pub entry_id: LexicalEntryId,
    pub sense_id: SenseId,
    pub outcome: VisualAssessmentOutcome,
    pub rationale: String,
    pub representations: Vec<VisualAssessmentRepresentation>,
    pub provenance: VisualProvenance,
    pub input_sha256: String,
    pub review_status: ReviewStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VisualDataset {
    pub methodology: VisualMethodology,
    pub families: Vec<VisualFamily>,
    pub representations: Vec<VisualRepresentation>,
    pub assessments: Vec<VisualAssessment>,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum VisualError {
    #[error("invalid visual methodology: {0}")]
    Methodology(&'static str),
    #[error("invalid visual family: {0}")]
    Family(String),
    #[error("invalid visual representation: {0}")]
    Representation(&'static str),
    #[error("visual assessment target {entry_id}:{sense_id} does not identify an active sense")]
    Target { entry_id: u32, sense_id: u32 },
    #[error("visual assessment input fingerprint is stale for sense {0}")]
    Stale(u32),
}

fn normalized_text(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn normalized_label(value: &str) -> String {
    normalized_text(value).to_lowercase()
}

fn canonical_text(value: &str, limit: usize) -> bool {
    !value.is_empty()
        && value.chars().count() <= limit
        && !value.chars().any(char::is_control)
        && normalized_text(value) == value
}

fn checksum(value: &str) -> bool {
    value.len() == 64
        && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}
