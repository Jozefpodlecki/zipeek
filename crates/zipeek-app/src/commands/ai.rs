use serde_json::Value;
use tauri::{State, command};
use zipeek_native::services::ai::AiHealthReport;

use super::error::CommandError;
use zipeek_native::services::ai::NativeAi;

#[command]
pub async fn ai_models(
    endpoint: String,
    key: String,
    service: State<'_, NativeAi>,
) -> Result<Vec<String>, CommandError> {
    Ok(service.models(endpoint, key).await?)
}

#[command]
pub async fn ai_probe(
    endpoint: String,
    key: String,
    service: State<'_, NativeAi>,
) -> Result<AiHealthReport, CommandError> {
    Ok(service.probe(endpoint, key).await)
}

#[command]
pub async fn ai_complete(
    endpoint: String,
    model: String,
    messages: Vec<Value>,
    key: String,
    schema: Option<Value>,
    max_tokens: Option<u32>,
    service: State<'_, NativeAi>,
) -> Result<String, CommandError> {
    Ok(service
        .complete(endpoint, model, messages, key, schema, max_tokens)
        .await?)
}
