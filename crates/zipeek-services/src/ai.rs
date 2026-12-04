use serde_json::{Value, json};

use crate::{AppServices, RuntimeKind, ServiceError, tauri::commands};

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
        self.0.runtime() == RuntimeKind::Desktop
    }

    pub async fn complete(
        &self,
        endpoint: &str,
        model: &str,
        messages: Vec<Value>,
        key: &str,
        schema: Option<Value>,
        max_tokens: Option<u32>,
    ) -> Result<String, ServiceError> {
        self.0
            .native()?
            .execute::<commands::AiComplete>(&json!({
                "endpoint": endpoint, "model": model, "messages": messages, "key": key,
                "schema": schema, "maxTokens": max_tokens,
            }))
            .await
            .map_err(ServiceError::from)
    }

    pub async fn probe(&self, endpoint: &str, key: &str) -> Result<AiHealthReport, ServiceError> {
        self.0
            .native()?
            .execute::<commands::AiProbe>(&json!({"endpoint": endpoint, "key": key}))
            .await
            .map_err(ServiceError::from)
    }

    pub async fn models(&self, endpoint: &str, key: &str) -> Result<Vec<String>, ServiceError> {
        self.0
            .native()?
            .execute::<commands::AiModels>(&json!({"endpoint": endpoint, "key": key}))
            .await
            .map_err(ServiceError::from)
    }
}
