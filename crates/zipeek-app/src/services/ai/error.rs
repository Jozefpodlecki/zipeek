use serde::{Serialize, Serializer};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AiError {
    #[error("{0}")]
    InvalidEndpoint(String),
    #[error("{0}")]
    InvalidRequest(String),
    #[error("AI service is unavailable: {0}")]
    Transport(String),
    #[error("{0}")]
    Rejected(String),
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
        serializer.serialize_str(&self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_error_remains_a_safe_message() {
        let error = AiError::OutputLimit;
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            "AI output limit reached"
        );
    }
}
