use zipeek_services::ai::AiService;

pub(super) async fn complete(
    capability: &AiService,
    endpoint: &str,
    model: &str,
    messages: Vec<serde_json::Value>,
    key: &str,
    schema: Option<serde_json::Value>,
    max_tokens: Option<u32>,
) -> Result<String, String> {
    capability
        .complete(endpoint, model, messages, key, schema, max_tokens)
        .await
        .map_err(|error| error.to_string())
}

pub(super) async fn models(
    capability: &AiService,
    endpoint: &str,
    key: &str,
) -> Result<Vec<String>, String> {
    capability
        .models(endpoint, key)
        .await
        .map_err(|error| error.to_string())
}
