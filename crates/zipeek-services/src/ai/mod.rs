use serde_json::{Value, json};
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

use crate::{AppServices, ServiceError, TauriError, tauri::commands};

#[derive(Clone, Debug, serde::Deserialize, PartialEq, Eq)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum AiHealthReport {
    Reachable { models: Vec<String> },
    NoModels,
    Unreachable { message: String },
    Timeout,
    AuthenticationRequired,
    Incompatible { message: String },
    Rejected { message: String },
    InvalidConfiguration { message: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct AiService(pub(crate) AppServices);

impl AiService {
    pub fn enabled(&self) -> bool {
        self.0.runtime().supports_managed_services()
    }

    pub async fn complete(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        key: &str,
        schema: Option<Value>,
        max_tokens: Option<u32>,
    ) -> Result<String, AiFailure> {
        self.0
            .desktop_native()
            .map_err(ai_failure)?
            .execute::<commands::AiComplete>(&json!({
                "endpoint": endpoint, "model": model, "messages": messages, "key": key,
                "schema": schema, "maxTokens": max_tokens,
            }))
            .await
            .map_err(ai_failure)
    }

    pub async fn probe(&self, endpoint: &str, key: &str) -> Result<AiHealthReport, ServiceError> {
        self.0
            .desktop_native()?
            .execute::<commands::AiProbe>(&json!({"endpoint": endpoint, "key": key}))
            .await
            .map_err(ServiceError::from)
    }

    pub async fn models(&self, endpoint: &str, key: &str) -> Result<Vec<String>, AiFailure> {
        self.0
            .desktop_native()
            .map_err(ai_failure)?
            .execute::<commands::AiModels>(&json!({"endpoint": endpoint, "key": key}))
            .await
            .map_err(ai_failure)
    }
}

fn ai_failure(error: TauriError) -> AiFailure {
    match error {
        TauriError::Ai(failure) => failure,
        TauriError::BridgeUnavailable | TauriError::ApiUnavailable(_) => {
            AiFailure::new(AiFailureClass::Unavailable, error.to_string())
        }
        _ => AiFailure::new(AiFailureClass::Permanent, error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::{AiFailure, AiFailureClass, TauriError, ai_failure};

    #[test]
    fn native_rejection_reaches_service_with_identity_intact() {
        for status in [400, 422, 429, 503, 504] {
            let failure = AiFailure::http(status, "native diagnostic");
            let decoded = serde_json::from_value(serde_json::to_value(&failure).unwrap()).unwrap();
            assert_eq!(ai_failure(TauriError::Ai(decoded)), failure);
        }
    }

    #[test]
    fn missing_bridge_is_unavailable_without_http_status() {
        let failure = ai_failure(TauriError::BridgeUnavailable);
        assert_eq!(failure.class, AiFailureClass::Unavailable);
        assert_eq!(failure.status, None);
        assert!(failure.retryable());
    }
}

#[cfg(feature = "ai-execution")]
mod execution;
#[cfg(feature = "ai-execution")]
pub use execution::{AiRuntime, AiConfiguration, AiConnectionTrace, AiTraceMessage, TranslationOutcome, TranslationTask};
