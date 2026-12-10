use std::{error::Error, fmt, rc::Rc};
use wasm_bindgen::JsValue;

use zipeek_browser::js_interop::JsInteropError;

use zipeek_application::practice::observations::PracticeObservationError;

#[derive(Clone, Copy, Debug)]
pub enum StorageOperation {
    Read,
    Write,
    Verify,
    Erase,
}

impl fmt::Display for StorageOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Read => "read",
            Self::Write => "save",
            Self::Verify => "verify",
            Self::Erase => "erase",
        };
        f.write_str(name)
    }
}

#[derive(Debug)]
pub enum ObservationStorageError {
    BrowserStorage(JsInteropError),
    Observation(PracticeObservationError),
    TooLarge,
    Conflict,
    Missing,
    KeyMismatch,
    InboxChanged,
}

impl ObservationStorageError {
    pub fn browser(operation: StorageOperation, error: JsValue) -> Self {
        let operation = match operation {
            StorageOperation::Read => "Reading Practice observations",
            StorageOperation::Write => "Saving Practice observations",
            StorageOperation::Verify => "Verifying Practice observations",
            StorageOperation::Erase => "Erasing Practice observations",
        };
        Self::BrowserStorage(JsInteropError::new(operation, error))
    }
}

impl From<PracticeObservationError> for ObservationStorageError {
    fn from(value: PracticeObservationError) -> Self {
        Self::Observation(value)
    }
}

impl fmt::Display for ObservationStorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BrowserStorage(error) => write!(f, "{error}"),
            Self::Observation(error) => write!(f, "{error}"),
            Self::TooLarge => write!(f, "Practice observation exceeds the storage limit"),
            Self::Conflict => write!(f, "Conflicting previously saved Practice observation"),
            Self::Missing => write!(
                f,
                "Practice observation disappeared during inbox enumeration"
            ),
            Self::KeyMismatch => write!(f, "Practice observation key does not match its identity"),
            Self::InboxChanged => write!(f, "Practice observation inbox changed during read"),
        }
    }
}

impl Error for ObservationStorageError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::BrowserStorage(error) => Some(error),
            Self::Observation(error) => Some(error),
            _ => None,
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
        matches!(self.0.as_ref(), ObservationStorageError::Conflict)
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
