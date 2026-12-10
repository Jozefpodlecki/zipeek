use crate::practice::observations::ObservationFailure;
use thiserror::Error;
use zipeek_application::practice::observations::PracticeObservationError;
use zipeek_application::practice::session::{EvidenceSubmissionError, SessionStateError};
use zipeek_browser::js_interop::JsInteropError;
use zipeek_browser::storage::{BrowserLockError, StorageGenerationError};

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PracticeSessionError {
    #[error(transparent)]
    State(#[from] SessionStateError),
    #[error("Practice session not found")]
    NotFound,
    #[error(transparent)]
    Evidence(#[from] EvidenceSubmissionError),
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
    #[error(transparent)]
    BrowserStorage(#[from] JsInteropError),
    #[error("Practice observation recording failed: {0}")]
    Observation(#[from] ObservationFailure),
    #[error("Practice session storage failed: {0}")]
    Storage(String),
    #[error("Practice session storage failed: {0}")]
    Generation(#[from] StorageGenerationError),
}

impl From<PracticeObservationError> for PracticeSessionError {
    fn from(error: PracticeObservationError) -> Self {
        Self::Observation(ObservationFailure::from(error))
    }
}
