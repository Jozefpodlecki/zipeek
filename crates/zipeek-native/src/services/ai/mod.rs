mod client;
#[cfg(debug_assertions)]
use std::sync::Arc;
use serde_json::Value;
mod error;
#[cfg(debug_assertions)]
mod inference_gate;
mod model;
#[cfg(debug_assertions)]
pub use inference_gate::InferenceGate;

pub use error::AiError;

#[derive(serde::Serialize)]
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

pub struct NativeAi {
    #[cfg(debug_assertions)]
    gate: Arc<InferenceGate>,
}

impl NativeAi {
    pub fn new() -> Self {
        Self {
            #[cfg(debug_assertions)]
            gate: Arc::new(InferenceGate::new()),
        }
    }

    #[cfg(debug_assertions)]
    pub fn refinement_gate(&self) -> Arc<InferenceGate> {
        self.gate.clone()
    }

    #[cfg(debug_assertions)]
    pub fn validate_refinement_endpoint(endpoint: &str, key: &str) -> Result<(), AiError> {
        client::validate_credentials(endpoint, key).map(|_| ())
    }

    pub async fn models(&self, endpoint: String, key: String) -> Result<Vec<String>, AiError> {
        client::models(endpoint, key).await
    }

    pub async fn probe(&self, endpoint: String, key: String) -> AiHealthReport {
        match self.models(endpoint, key).await {
            Ok(models) if models.is_empty() => AiHealthReport::NoModels,
            Ok(models) => AiHealthReport::Reachable { models },
            Err(AiError::AuthenticationRequired) => AiHealthReport::AuthenticationRequired,
            Err(AiError::Rejected(failure))
                if failure
                    .status
                    .is_some_and(|status| matches!(status, 401 | 403)) =>
            {
                AiHealthReport::AuthenticationRequired
            }
            Err(AiError::Timeout) => AiHealthReport::Timeout,
            Err(AiError::Transport(message)) => AiHealthReport::Unreachable { message },
            Err(AiError::InvalidResponse(message)) => AiHealthReport::Incompatible { message },
            Err(AiError::InvalidEndpoint(message) | AiError::InvalidRequest(message)) => {
                AiHealthReport::InvalidConfiguration { message }
            }
            Err(error) => AiHealthReport::Rejected {
                message: error.to_string(),
            },
        }
    }

    pub async fn complete(
        &self,
        endpoint: String,
        model: String,
        messages: Vec<Value>,
        key: String,
        schema: Option<Value>,
        max_tokens: Option<u32>,
    ) -> Result<String, AiError> {
        #[cfg(debug_assertions)]
        let _permit = self
            .gate
            .foreground()
            .await
            .map_err(|_| AiError::TaskFailed("inference"))?;
        client::complete(endpoint, model, messages, key, schema, max_tokens).await
    }
}
