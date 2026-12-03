use thiserror::Error;
use zipeek_pedagogy::learning::RecordingError;
use super::super::JsInteropError;

#[derive(Debug, Error)]
pub enum PersonalHistoryError {
    #[error(transparent)]
    Recording(#[from] RecordingError),
    #[error("Invalid learning data: {0}")]
    Validation(String),
    #[error("Invalid session count")]
    InvalidSessionCount,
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
    #[error("Missing learning database window")]
    MissingWindow,
    #[error("Origin private storage is unavailable")]
    StorageUnavailable,
    #[error("Invalid personal database path")]
    InvalidPath,
    #[error("Invalid learning snapshot size")]
    InvalidSize,
    #[error("{0}")]
    SizeLimit(String),
    #[error("Personal database changed during snapshot")]
    Changed,
    #[error("Unexpected browser response while {0}")]
    UnexpectedResponse(&'static str),
    #[error(transparent)]
    Browser(#[from] JsInteropError),
}
