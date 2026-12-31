use serde::Serialize;
use thiserror::Error;

use crate::readiness::HostReadinessError;
use zipeek_native::database::DatabaseError;
#[cfg(desktop)]
use zipeek_native::services::{ServiceError, ai::AiError, image::ImageError};
#[cfg(any(desktop, target_os = "android"))]
use zipeek_native::services::speech::SpeechError;

#[derive(Debug, Error, Serialize)]
#[serde(untagged)]
pub enum CommandError {
    #[error(transparent)]
    HostReadiness(#[from] HostReadinessError),

    #[cfg(desktop)]
    #[error(transparent)]
    Service(#[from] ServiceError),

    #[cfg(desktop)]
    #[error(transparent)]
    Image(#[from] ImageError),
    #[cfg(any(desktop, target_os = "android"))]
    #[error(transparent)]
    Speech(#[from] SpeechError),
    #[cfg(desktop)]
    #[error(transparent)]
    Ai(#[from] AiError),
    #[error(transparent)]
    Database(#[from] DatabaseError),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(desktop)]
    #[test]
    fn service_error_converts_and_retains_ipc_shape() {
        let error: CommandError = ServiceError::ExecutableMissing("missing".into()).into();
        assert_eq!(error.to_string(), "missing");
        assert_eq!(
            serde_json::to_value(error).expect("service error serialization"),
            serde_json::json!({"kind":"executable_missing","details":"missing"})
        );
    }

    #[cfg(desktop)]
    #[test]
    fn ai_errors_preserve_structured_ipc_contract() {
        let ai: CommandError = AiError::OutputLimit.into();
        let speech: CommandError = SpeechError::Http(503).into();
        let value = serde_json::to_value(ai).unwrap();
        assert_eq!(value["service"], "language_ai");
        assert_eq!(value["class"], "output_limit");
        assert_eq!(
            serde_json::to_value(speech).unwrap(),
            "Speech service responded with HTTP 503"
        );
    }

    #[test]
    fn host_initialization_failure_retains_ipc_shape() {
        let error: CommandError =
            HostReadinessError::HostInitializationFailed("setup failed".into()).into();
        assert_eq!(
            serde_json::to_value(error).expect("host readiness error serialization"),
            serde_json::json!({"kind":"host_initialization_failed","details":"setup failed"})
        );
    }

    #[test]
    fn database_error_converts_and_retains_ipc_shape() {
        let error: CommandError = DatabaseError::WorkerUnavailable.into();
        assert_eq!(error.to_string(), "Native database worker exited");
        assert_eq!(
            serde_json::to_value(error).expect("database error serialization"),
            serde_json::json!({"kind":"worker_unavailable"})
        );
    }
}
