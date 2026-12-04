use std::{error::Error, fmt};

#[derive(Debug)]
pub enum PracticeObservationError {
    MissingOutcome,
    MissingTimestamp,
    InvalidIdentityOrTimestamp,
    InvalidAssessment,
    Json(serde_json::Error),
}

impl fmt::Display for PracticeObservationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingOutcome => write!(f, "Missing completed exercise outcome"),
            Self::MissingTimestamp => write!(f, "Missing completed exercise timestamp"),
            Self::InvalidIdentityOrTimestamp => {
                write!(f, "Invalid Practice observation identity or timestamps")
            }
            Self::InvalidAssessment => write!(f, "Invalid assessed Practice evidence"),
            Self::Json(error) => write!(f, "Cannot serialize Practice observation: {error}"),
        }
    }
}

impl Error for PracticeObservationError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub enum StorageOperation {
    Read,
    Write,
    Enumerate,
    Verify,
    Erase,
}

impl fmt::Display for StorageOperation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Read => "read",
            Self::Write => "save",
            Self::Enumerate => "enumerate",
            Self::Verify => "verify",
            Self::Erase => "erase",
        };
        f.write_str(name)
    }
}

#[derive(Debug)]
pub enum ObservationStorageError {
    BrowserStorage {
        operation: StorageOperation,
        detail: String,
    },
    Observation(PracticeObservationError),
    TooLarge,
    Conflict,
    Missing,
    KeyMismatch,
    InboxChanged,
}

impl ObservationStorageError {
    pub fn browser(operation: StorageOperation, error: wasm_bindgen::JsValue) -> Self {
        Self::BrowserStorage {
            operation,
            detail: format!("{error:?}"),
        }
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
            Self::BrowserStorage { operation, detail } => {
                write!(f, "Cannot {operation} Practice observations: {detail}")
            }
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
            Self::Observation(error) => Some(error),
            _ => None,
        }
    }
}
