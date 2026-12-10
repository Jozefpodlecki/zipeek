use std::{error::Error, fmt, rc::Rc};
use zipeek_application::practice::observations::{
    ObservationJournalError, PracticeObservationError,
};
use zipeek_browser::js_interop::JsInteropError;
use zipeek_browser::storage::StorageGenerationError;

#[derive(Debug)]
pub enum ObservationStorageError {
    BrowserStorage(JsInteropError),
    Journal(ObservationJournalError),
    Generation(StorageGenerationError),
}

impl From<StorageGenerationError> for ObservationStorageError {
    fn from(error: StorageGenerationError) -> Self {
        Self::Generation(error)
    }
}

impl From<JsInteropError> for ObservationStorageError {
    fn from(error: JsInteropError) -> Self {
        Self::BrowserStorage(error)
    }
}

impl From<ObservationJournalError> for ObservationStorageError {
    fn from(error: ObservationJournalError) -> Self {
        Self::Journal(error)
    }
}

impl From<PracticeObservationError> for ObservationStorageError {
    fn from(error: PracticeObservationError) -> Self {
        Self::Journal(error.into())
    }
}

impl fmt::Display for ObservationStorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BrowserStorage(error) => write!(f, "{error}"),
            Self::Journal(error) => write!(f, "{error}"),
            Self::Generation(error) => write!(f, "{error}"),
        }
    }
}

impl Error for ObservationStorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::BrowserStorage(error) => Some(error),
            Self::Journal(error) => Some(error),
            Self::Generation(error) => Some(error),
        }
    }
}

#[derive(Clone, Debug)]
pub struct ObservationFailure(Rc<ObservationStorageError>);

impl ObservationFailure {
    pub fn new(error: ObservationStorageError) -> Self {
        Self(Rc::new(error))
    }

    pub fn is_conflict(&self) -> bool {
        matches!(
            self.0.as_ref(),
            ObservationStorageError::Journal(ObservationJournalError::Conflict)
        )
    }
}

impl PartialEq for ObservationFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Eq for ObservationFailure {}

impl fmt::Display for ObservationFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self.0.as_ref(), f)
    }
}

impl Error for ObservationFailure {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(self.0.as_ref())
    }
}

impl From<PracticeObservationError> for ObservationFailure {
    fn from(error: PracticeObservationError) -> Self {
        Self::new(ObservationStorageError::from(error))
    }
}
