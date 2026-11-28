use serde_json::{Value, json};

use crate::{AppServices, RuntimeKind, ServiceError, tauri::commands};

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

    pub async fn models(&self, endpoint: &str, key: &str) -> Result<Vec<String>, ServiceError> {
        self.0
            .native()?
            .execute::<commands::AiModels>(&json!({"endpoint": endpoint, "key": key}))
            .await
            .map_err(ServiceError::from)
    }
}
