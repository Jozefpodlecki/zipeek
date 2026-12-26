use std::{net::SocketAddr, time::Duration};
use zipeek_local_tls::*;

use serde_json::Value;
use zipeek_ai_protocol::failure::*;

use crate::services::native_http::{HttpRequest, HttpResponse, Method, Transport, request};

use super::{error::AiError, model::ChatRequest};

const MAX_AI_BODY: usize = 4 * 1024 * 1024;

pub fn validated_endpoint(endpoint: &str) -> Result<SocketAddr, AiError> {
    if is_managed_ai_url(endpoint) {
        return Ok(SocketAddr::from(([127, 0, 0, 1], AI_PORT)));
    }
    let authority = endpoint.trim().strip_prefix("http://").ok_or_else(|| {
        AiError::InvalidEndpoint(
            "Use the managed HTTPS endpoint or an HTTP private-network LM Studio endpoint".into(),
        )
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
    if address.ip().is_loopback() && address.port() == AI_PORT {
        return Err(AiError::InvalidEndpoint(
            "Zipeek Local AI requires HTTPS".into(),
        ));
    }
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

pub async fn models(endpoint: String, key: String) -> Result<Vec<String>, AiError> {
    let address = validate_credentials(&endpoint, &key)?;
    let transport = if is_managed_ai_url(&endpoint) {
        Transport::ManagedTls
    } else {
        Transport::ExternalHttp
    };
    let bytes = tokio::task::spawn_blocking(move || {
        let authorization = if key.is_empty() {
            None
        } else {
            Some(format!("Bearer {key}"))
        };
        let headers = authorization
            .as_ref()
            .map_or_else(Vec::new, |value| vec![("Authorization", value.as_str())]);
        let HttpResponse {
            status,
            body: bytes,
        } = request(
            transport,
            address,
            HttpRequest {
                method: Method::Get,
                path: "/v1/models",
                content_type: "application/json",
                payload: &[],
                extra_headers: &headers,
                max_body: MAX_AI_BODY,
                timeout: Duration::from_secs(20),
            },
        )
        .map_err(AiError::from)?;
        if status != 200 {
            return Err(AiError::Rejected(AiFailure::http_response(
                status,
                &String::from_utf8_lossy(&bytes),
                &key,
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
    let transport = if is_managed_ai_url(&endpoint) {
        Transport::ManagedTls
    } else {
        Transport::ExternalHttp
    };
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
    tokio::task::spawn_blocking(move || {
        let authorization = if key.is_empty() {
            None
        } else {
            Some(format!("Bearer {key}"))
        };
        let headers = authorization
            .as_ref()
            .map_or_else(Vec::new, |value| vec![("Authorization", value.as_str())]);
        let HttpResponse {
            status,
            body: response,
        } = request(
            transport,
            address,
            HttpRequest {
                method: Method::Post,
                path: "/v1/chat/completions",
                content_type: "application/json",
                payload: &bytes,
                extra_headers: &headers,
                max_body: MAX_AI_BODY,
                timeout: HTTP_COMPLETION_DEADLINE,
            },
        )
        .map_err(AiError::from)?;
        if status != 200 {
            return Err(AiError::Rejected(AiFailure::http_response(
                status,
                &String::from_utf8_lossy(&response),
                &key,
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
    use super::*;

    #[test]
    fn blocks_untrusted_destination_and_credentials() {
        assert!(validated_endpoint("https://localhost:1430/v1").is_ok());
        assert!(validated_endpoint("http://127.0.0.1:1430/v1").is_err());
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
    fn http_failures_preserve_status_and_retry_policy() {
        for status in [400, 422, 429, 503, 504] {
            let error = super::AiError::Rejected(super::AiFailure::http(status, "HTTP rejection"));
            let failure = error.failure();
            assert_eq!(failure.status, Some(status));
            assert_eq!(
                failure.structured_request_rejected(),
                matches!(status, 400 | 422)
            );
            assert_eq!(failure.retryable(), matches!(status, 429 | 503 | 504));
            let restored: super::AiFailure =
                serde_json::from_value(serde_json::to_value(error).unwrap()).unwrap();
            assert_eq!(restored, failure);
        }
    }
}
