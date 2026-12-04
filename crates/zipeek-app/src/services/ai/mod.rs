mod client;
mod error;
mod model;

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

#[derive(Default)]
pub struct NativeAi;

impl NativeAi {
    pub fn new() -> Self {
        Self
    }

    pub async fn models(&self, endpoint: String, key: String) -> Result<Vec<String>, AiError> {
        client::models(endpoint, key).await
    }

    pub async fn probe(&self, endpoint: String, key: String) -> AiHealthReport {
        match self.models(endpoint, key).await {
            Ok(models) if models.is_empty() => AiHealthReport::NoModels,
            Ok(models) => AiHealthReport::Reachable { models },
            Err(AiError::AuthenticationRequired) => AiHealthReport::AuthenticationRequired,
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
        messages: Vec<serde_json::Value>,
        key: String,
        schema: Option<serde_json::Value>,
        max_tokens: Option<u32>,
    ) -> Result<String, AiError> {
        client::complete(endpoint, model, messages, key, schema, max_tokens).await
    }
}
