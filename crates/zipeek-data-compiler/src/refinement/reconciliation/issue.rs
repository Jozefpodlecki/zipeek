use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Error)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReconciliationIssue {
    #[error("cross-reference or mixed definition requires editorial resolution")]
    UnsupportedReference,
    #[error("abbreviation target or sense scope requires editorial resolution")]
    AbbreviationScope,
    #[error("reference target is missing or has an unsupported annotation")]
    InvalidTarget,
    #[error("reference target {target} has no matching record for reading {reading}")]
    MissingTarget { target: String, reading: String },
    #[error("reference target {target} {reading} has multiple distinct candidates: {candidates:?}")]
    AmbiguousTarget {
        target: String,
        reading: String,
        candidates: Vec<u32>,
    },
    #[error("variant changes pronunciation from {reading} to {target_reading}")]
    DifferentReading {
        reading: String,
        target_reading: String,
    },
    #[error("reference chain is cyclic (record {record_id})")]
    Cycle { record_id: u32 },
    #[error("reference chain reaches unresolved record {record_id}")]
    UnresolvedTarget { record_id: u32 },
    #[error(
        "spelling {form} {reading} belongs to multiple independently defined or unresolved source groups"
    )]
    SpellingConflict { form: String, reading: String },
    #[error(
        "group overlaps existing canonical coverage; an explicit identity-preserving merge is required"
    )]
    ExistingCoverage,
    #[error(
        "existing canonical headword and reading require an explicit merge or homograph decision"
    )]
    ExistingCanonical,
}

impl ReconciliationIssue {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedReference => "unsupported_reference",
            Self::AbbreviationScope => "abbreviation_scope",
            Self::InvalidTarget => "invalid_target",
            Self::MissingTarget { .. } => "missing_target",
            Self::AmbiguousTarget { .. } => "ambiguous_target",
            Self::DifferentReading { .. } => "different_reading",
            Self::Cycle { .. } => "cycle",
            Self::UnresolvedTarget { .. } => "unresolved_target",
            Self::SpellingConflict { .. } => "spelling_conflict",
            Self::ExistingCoverage => "existing_coverage",
            Self::ExistingCanonical => "existing_canonical",
        }
    }
}

#[derive(Debug, Error)]
pub enum ReconciliationError {
    #[error("failed to encode reconciliation plan: {0}")]
    Encode(#[source] serde_json::Error),
    #[error("CC-CEDICT record {record_id} is missing or lacks required forms/reading/glosses")]
    InvalidRecord { record_id: u32 },
    #[error("reconciliation expected {expected} source dispositions, found {actual}")]
    RecordCount { expected: u32, actual: usize },
    #[error("reconciliation group {owner} has invalid membership or preferred identity")]
    InvalidGroup { owner: u32 },
    #[error("reconciliation contains no disposition for source record {record_id}")]
    MissingDisposition { record_id: u32 },
    #[error(
        "checkpoint outcome for source record {record_id} contradicts its reconciliation group"
    )]
    OutcomeMismatch { record_id: u32 },
    #[error(
        "proposal for group {owner} has incorrect preferred or related form provenance for source {record_id}"
    )]
    FormProvenanceMismatch { owner: u32, record_id: u32 },
    #[error(
        "proposal for group {owner} has incorrect CEDICT provenance: expected {expected:?}, found {actual:?}"
    )]
    ProvenanceMismatch {
        owner: u32,
        expected: Vec<u32>,
        actual: Vec<u32>,
    },
}
