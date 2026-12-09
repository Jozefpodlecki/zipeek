use super::super::private_storage::PrivateStorageError;
use thiserror::Error;
use crate::word_sets::MemberCheckError;
use zipeek_pedagogy::learning::RecordingError;

#[derive(Debug, Error)]
pub enum PersonalHistoryError {
    #[error(transparent)]
    Recording(#[from] RecordingError),
    #[error("Invalid learning data: {0}")]
    Validation(String),
    #[error("Simulation batch recovery failed after {original}; recovery: {recovery}")]
    SimulationRecovery {
        original: Box<super::super::DbError>,
        recovery: Box<super::super::DbError>,
    },
    #[error("Learning event recovery failed after {original}; recovery: {recovery}")]
    LearningRecovery {
        original: Box<super::super::DbError>,
        recovery: Box<super::super::DbError>,
    },
    #[error("Recovered simulation batch has partial or conflicting event markers; refusing retry")]
    InconsistentSimulationBatch,
    #[error("Invalid session count")]
    InvalidSessionCount,
    #[error(transparent)]
    WordSetMembership(#[from] MemberCheckError),
    #[error("Word Set {0} read-back mismatch")]
    WordSetReadBack(&'static str),
    #[error("Conflicting event {0}")]
    ConflictingEvent(String),
    #[error("Read-back failed for event {0}")]
    EventReadBack(String),
    #[error("Learning history JSON decoding failed: {0}")]
    Json(#[source] serde_json::Error),
    #[error("Learning history serialization failed: {0}")]
    Serialization(#[source] serde_wasm_bindgen::Error),
}

#[derive(Debug, Error)]
pub enum SnapshotError {
    #[error(transparent)]
    Storage(#[from] PrivateStorageError),
    #[error("{0}")]
    SizeLimit(String),
    #[error("Personal database changed during snapshot")]
    Changed,
}
