use std::{net::SocketAddr, time::Duration};

use serde_json::Value;

use crate::services::native_http;

use super::{error::AiError, model::ChatRequest};

const MAX_AI_BODY: usize = 4 * 1024 * 1024;

pub fn validated_endpoint(endpoint: &str) -> Result<SocketAddr, AiError> {
    let authority = endpoint.trim().strip_prefix("http://").ok_or_else(|| {
        AiError::InvalidEndpoint("Native AI supports HTTP private-network endpoints only".into())
    })?;
    let (host, path) = authority
        .split_once('/')
        .ok_or_else(|| AiError::InvalidEndpoint("AI endpoint must end with /v1".into()))?;
    if !matches!(path, "v1" | "v1/") || host.contains('@') || host.contains('?') {
        return Err(AiError::InvalidEndpoint(
            "Invalid native AI endpoint".into(),
        ));
    }
    let address: SocketAddr = host.parse().map_err(|_| {
        AiError::InvalidEndpoint("Native AI requires an IPv4 address and port".into())
    })?;
    match address {
        SocketAddr::V4(value)
            if (value.ip().is_loopback() && value.port() != 0)
                || ((value.ip().is_private() || value.ip().is_loopback())
                    && value.port() == 1234) =>
        {
            Ok(address)
        }
        _ => Err(AiError::InvalidEndpoint(
            "Native AI permits loopback ports or private-network LM Studio :1234".into(),
        )),
    }
}

pub fn validate_credentials(endpoint: &str, key: &str) -> Result<SocketAddr, AiError> {
    let address = validated_endpoint(endpoint)?;
    if key.len() > 512
        || key
            .chars()
            .any(|character| character == '\r' || character == '\n')
    {
        return Err(AiError::InvalidRequest("Invalid AI credentials".into()));
    }
    if !key.is_empty() && !address.ip().is_loopback() {
        return Err(AiError::InvalidRequest(
            "API keys cannot be sent over an unencrypted LAN connection".into(),
        ));
    }
    Ok(address)
}

fn classify_ai_http_failure(status: u16, body: &[u8]) -> String {
    let diagnostic = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .pointer("/error/message")
                .or_else(|| value.get("error"))
                .and_then(Value::as_str)
                .map(|message| {
                    let message = message.to_ascii_lowercase();
                    if message.starts_with("model unavailable:") {
                        "model_mismatch: selected model is not loaded by the AI server; refresh AI model selection"
                    } else if message.contains("response_format") || message.contains("json_schema") {
                        "schema_rejected: server does not accept this structured response format"
                    } else if message.contains("context budget") || message.contains("context length") {
                        "context_limit: request exceeds the model context budget"
                    } else if message.contains("unsupported message role") {
                        "invalid_messages: unsupported chat role"
                    } else {
                        "invalid_request: server rejected the request"
                    }
                })
        })
        .unwrap_or("unknown_rejection: server did not return a recognized error response");
    format!("AI request rejected (HTTP {status}): {diagnostic}")
}

pub async fn models(endpoint: String, key: String) -> Result<Vec<String>, AiError> {
    let address = validate_credentials(&endpoint, &key)?;
    let bytes = tauri::async_runtime::spawn_blocking(move || {
        let authorization = if key.is_empty() {
            None
        } else {
            Some(format!("Bearer {key}"))
        };
        let headers = authorization
            .as_ref()
            .map_or_else(Vec::new, |value| vec![("Authorization", value.as_str())]);
        let (status, bytes) = native_http::request(
            address,
            "/v1/models",
            "GET",
            "application/json",
            &[],
            &headers,
            MAX_AI_BODY,
            Duration::from_secs(20),
        )
        .map_err(|message| {
            if message == "Native service response timed out" {
                AiError::Timeout
            } else {
                AiError::Transport(message)
            }
        })?;
        if matches!(status, 401 | 403) {
            return Err(AiError::AuthenticationRequired);
        }
        if status != 200 {
            return Err(AiError::Rejected(format!(
                "AI model discovery returned HTTP {status}"
            )));
        }
        Ok::<_, AiError>(bytes)
    })
    .await
    .map_err(|_| AiError::TaskFailed("discovery"))??;
    let response: Value = serde_json::from_slice(&bytes)
        .map_err(|_| AiError::InvalidResponse("Invalid AI model list".into()))?;
    let entries = response
        .get("data")
        .and_then(Value::as_array)
        .ok_or_else(|| AiError::InvalidResponse("AI model list is missing data".into()))?;
    let mut models = Vec::new();
    for entry in entries.iter().take(100) {
        let id = entry
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.trim().is_empty() && id.len() <= 256)
            .ok_or_else(|| {
                AiError::InvalidResponse(
                    "AI model list contains an invalid model identifier".into(),
                )
            })?;
        if !models.iter().any(|model: &String| model == id) {
            models.push(id.to_owned());
        }
    }
    Ok(models)
}

pub async fn complete(
    endpoint: String,
    model: String,
    messages: Vec<Value>,
    key: String,
    schema: Option<Value>,
    max_tokens: Option<u32>,
) -> Result<String, AiError> {
    let address = validate_credentials(&endpoint, &key)?;
    if model.trim().is_empty()
        || model.len() > 256
        || messages.is_empty()
        || messages.len() > 40
        || max_tokens.is_some_and(|tokens| !(64..=16384).contains(&tokens))
    {
        return Err(AiError::InvalidRequest("Invalid AI request".into()));
    }
    let payload = ChatRequest::new(model, messages, schema, max_tokens);
    let bytes = serde_json::to_vec(&payload)
        .map_err(|_| AiError::InvalidRequest("Invalid AI request".into()))?;
    if bytes.len() > 128 * 1024 {
        return Err(AiError::InvalidRequest("AI request too large".into()));
    }
    tauri::async_runtime::spawn_blocking(move || {
        let authorization = if key.is_empty() {
            None
        } else {
            Some(format!("Bearer {key}"))
        };
        let headers = authorization
            .as_ref()
            .map_or_else(Vec::new, |value| vec![("Authorization", value.as_str())]);
        let (status, response) = native_http::request(
            address,
            "/v1/chat/completions",
            "POST",
            "application/json",
            &bytes,
            &headers,
            MAX_AI_BODY,
            Duration::from_secs(180),
        )
        .map_err(AiError::Transport)?;
        if status != 200 {
            return Err(AiError::Rejected(classify_ai_http_failure(
                status, &response,
            )));
        }
        let value: Value = serde_json::from_slice(&response)
            .map_err(|_| AiError::InvalidResponse("Invalid AI completion response".into()))?;
        if value
            .pointer("/choices/0/finish_reason")
            .and_then(Value::as_str)
            == Some("length")
        {
            return Err(AiError::OutputLimit);
        }
        value
            .pointer("/choices/0/message/content")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty())
            .map(str::to_owned)
            .ok_or_else(|| AiError::InvalidResponse("AI returned no text".into()))
    })
    .await
    .map_err(|_| AiError::TaskFailed("inference"))?
}

#[cfg(test)]
mod tests {
    use super::{classify_ai_http_failure, validate_credentials, validated_endpoint};

    #[test]
    fn blocks_untrusted_destination_and_credentials() {
        assert!(validated_endpoint("http://127.0.0.1:1430/v1").is_ok());
        assert!(validated_endpoint("http://127.0.0.1:1235/v1").is_ok());
        assert!(validated_endpoint("http://127.0.0.1:0/v1").is_err());
        assert!(validated_endpoint("http://192.168.1.148:1234/v1/").is_ok());
        for url in [
            "https://example.com/v1",
            "http://8.8.8.8:1234/v1",
            "http://192.168.1.148:8888/v1",
            "http://user@192.168.1.148:1234/v1",
            "http://192.168.1.148:1234/v1/../../secret",
        ] {
            assert!(validated_endpoint(url).is_err(), "{url}");
        }
    }

    #[test]
    fn credentials_are_validated_for_every_native_ai_transport() {
        assert!(validate_credentials("http://127.0.0.1:1234/v1", "key").is_ok());
        assert!(validate_credentials("http://192.168.1.148:1234/v1", "").is_ok());
        assert!(validate_credentials("http://192.168.1.148:1234/v1", "key").is_err());
        assert!(validate_credentials("http://127.0.0.1:1234/v1", "key\r\n").is_err());
        assert!(validate_credentials("http://127.0.0.1:1234/v1", &"x".repeat(513)).is_err());
    }

    #[test]
    fn native_http_rejections_preserve_safe_failure_categories() {
        let model = classify_ai_http_failure(
            400,
            br#"{"error":{"message":"model unavailable: private-model-name"}}"#,
        );
        assert!(model.contains("model_mismatch"));
        assert!(!model.contains("private-model-name"));
        let schema = classify_ai_http_failure(
            400,
            br#"{"error":{"message":"response_format does not match the required strict schema"}}"#,
        );
        assert!(schema.contains("schema_rejected"));
        let invalid = classify_ai_http_failure(
            422,
            br#"{"error":{"message":"some unknown invalid user content"}}"#,
        );
        assert!(invalid.contains("invalid_request"));
        assert!(!invalid.contains("user content"));
        let malformed = classify_ai_http_failure(400, b"<html>secret</html>");
        assert!(malformed.contains("unknown_rejection"));
        assert!(!malformed.contains("secret"));
    }
}
