use crate::practice::observations::ObservationFailure;
use std::error::Error as StdError;
use std::{fmt, rc::Rc};
use thiserror::Error;
use zipeek_application::practice::CatalogueConfigurationError;
use zipeek_application::practice::observations::PracticeObservationError;
use zipeek_application::practice::session::*;
use zipeek_browser::js_interop::JsInteropError;
use zipeek_browser::storage::*;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum PracticeSessionError {
    #[error(
        "A practice session is active in another window. Finish or exit it before starting a new session."
    )]
    ActiveInAnotherWindow,
    #[error(transparent)]
    State(#[from] SessionStateError),
    #[error("Exercise is unavailable in this product or dictionary: {0}")]
    UnregisteredExercise(String),
    #[error("Saved exercise configuration is not admitted by the dictionary: {0}")]
    CatalogueConfiguration(#[source] CatalogueConfigurationFailure),
    #[error("Saved exercise requirements are not admitted by the dictionary: {0}")]
    CatalogueRequirements(String),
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

#[derive(Clone, Debug)]
pub struct CatalogueConfigurationFailure(Rc<CatalogueConfigurationError>);

impl PartialEq for CatalogueConfigurationFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for CatalogueConfigurationFailure {}

impl fmt::Display for CatalogueConfigurationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0.as_ref(), f)
    }
}

impl StdError for CatalogueConfigurationFailure {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        Some(self.0.as_ref())
    }
}

impl From<CatalogueConfigurationError> for PracticeSessionError {
    fn from(error: CatalogueConfigurationError) -> Self {
        Self::CatalogueConfiguration(CatalogueConfigurationFailure(Rc::new(error)))
    }
}
