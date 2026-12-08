use std::path::PathBuf;

use thiserror::Error;

use crate::error::CompilerError;

#[derive(Debug, Error)]
pub enum CorpusError {
    #[error(
        "{entries} candidates still have pending enrichment; resume enrichment before acceptance"
    )]
    PendingEnrichment { entries: usize },
    #[error("invalid refinement workspace {path:?}: {reason}")]
    Workspace { path: PathBuf, reason: String },
    #[error("reconciliation plan changed or is not a regular file: {path:?}")]
    ReconciliationChanged { path: PathBuf },
    #[error(
        "active canonical baseline changed since workspace creation; retain {path:?} and initialize a separate workspace"
    )]
    ActiveBaselineChanged { path: PathBuf },
    #[error("refinement seed, pinned source or catalogue baseline changed in {path:?}")]
    SeedBaselineChanged { path: PathBuf },
    #[error("invalid refinement window {first}..={last}: {reason}")]
    InvalidWindow {
        first: u32,
        last: u32,
        reason: String,
    },
    #[error("refinement window {first}..={last} failed: {source}; completed checkpoints retained")]
    WindowFailed {
        first: u32,
        last: u32,
        #[source]
        source: Box<CompilerError>,
    },
    #[error("refinement window {first}..={last}: {source}")]
    Coverage {
        first: u32,
        last: u32,
        #[source]
        source: CoverageError,
    },
    #[error("completed proposal batch changed: {path:?}")]
    ChangedBatch { path: PathBuf },
    #[error(
        "no completed windows contain lexical proposals; run refinement before requesting acceptance"
    )]
    NoProposals,
    #[error(
        "review digest does not match the completed proposal collection; validate and review again (current digest: {expected})"
    )]
    ReviewDigestMismatch { expected: String },
    #[error(
        "candidate output {path:?} overlaps protected source, active canonical or refinement state"
    )]
    ProtectedOutput { path: PathBuf },
}

#[derive(Debug, Error)]
pub enum CoverageError {
    #[error("expected {expected} source outcomes, found {actual}")]
    OutcomeCount { expected: usize, actual: usize },
    #[error("source record {record_id} is duplicated or outside the window")]
    RecordIdentity { record_id: u32 },
    #[error("proposal does not contain a CEDICT source identity")]
    MissingPrimarySource,
    #[error("source record {record_id} has invalid group deferral metadata")]
    InvalidDeferral { record_id: u32 },
    #[error("linked source record {record_id} has no committed group owner {owner}")]
    MissingOwner { record_id: u32, owner: u32 },
    #[error("duplicate staged spelling {form} {reading}")]
    DuplicateSpelling { form: String, reading: String },
    #[error("duplicate staged example in source group {owner}")]
    DuplicateExample { owner: u32 },
    #[error("source group {owner} has a missing form or reading")]
    InvalidSpelling { owner: u32 },
}
