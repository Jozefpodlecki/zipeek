use crate::services::native_http::HttpError;
use serde::{Serialize, Serializer};
use thiserror::Error;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

#[derive(Debug, Error)]
pub enum AiError {
    #[error("{0}")]
    InvalidEndpoint(String),
    #[error("{0}")]
    InvalidRequest(String),
    #[error("AI service is unavailable: {0}")]
    Transport(String),
    #[error("{0}")]
    Rejected(AiFailure),
    #[error("{0}")]
    InvalidResponse(String),
    #[error("Authentication required or credentials rejected")]
    AuthenticationRequired,
    #[error("AI service response timed out")]
    Timeout,
    #[error("AI output limit reached")]
    OutputLimit,
    #[error("AI {0} task stopped")]
    TaskFailed(&'static str),
}

impl Serialize for AiError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.failure().serialize(serializer)
    }
}

impl AiError {
    pub fn failure(&self) -> AiFailure {
        let class = match self {
            Self::Rejected(failure) => return failure.clone(),
            Self::Transport(_) => AiFailureClass::Unavailable,
            Self::Timeout => AiFailureClass::Deadline,
            Self::OutputLimit => AiFailureClass::OutputLimit,
            Self::AuthenticationRequired => AiFailureClass::AuthenticationRequired,
            Self::InvalidResponse(_) => AiFailureClass::InvalidResponse,
            _ => AiFailureClass::Permanent,
        };
        AiFailure::new(class, self.to_string())
    }
}

impl From<HttpError> for AiError {
    fn from(error: HttpError) -> Self {
        if error.is_timeout() {
            Self::Timeout
        } else {
            match error {
                HttpError::Invalid(detail) => Self::InvalidResponse(detail),
                _ => Self::Transport(error.to_string()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_error_preserves_failure_class() {
        let error = AiError::OutputLimit;
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            serde_json::json!({"service":"language_ai", "class":"output_limit", "status":null, "detail":"AI output limit reached"})
        );
    }
}
