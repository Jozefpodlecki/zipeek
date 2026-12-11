use serde_json::Value;
use zipeek_ai_protocol::failure::AiFailure;
use zipeek_services::ai::AiService;

pub async fn complete(
    capability: &AiService,
    endpoint: &str,
    model: &str,
    messages: Vec<Value>,
    key: &str,
    schema: Option<Value>,
    max_tokens: Option<u32>,
) -> Result<String, AiFailure> {
    capability
        .complete(endpoint, model, messages, key, schema, max_tokens)
        .await
}

pub async fn models(
    capability: &AiService,
    endpoint: &str,
    key: &str,
) -> Result<Vec<String>, AiFailure> {
    capability.models(endpoint, key).await
}
