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

