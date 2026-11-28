mod client;
mod error;
mod model;

pub use error::AiError;

#[derive(Default)]
pub struct NativeAi;

impl NativeAi {
    pub fn new() -> Self {
        Self
    }

    pub async fn models(&self, endpoint: String, key: String) -> Result<Vec<String>, AiError> {
        client::models(endpoint, key).await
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
