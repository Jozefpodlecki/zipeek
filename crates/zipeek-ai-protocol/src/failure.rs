use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
use std::{error::Error, fmt, time::Duration};

pub const HTTP_COMPLETION_DEADLINE: Duration = Duration::from_secs(300);

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiFailureClass {
    Transient,
    Permanent,
    Cancelled,
    Deadline,
    TransportTimeout,
    OutputLimit,
    ContextBudget,
    EmptyCompletion,
    Unavailable,
    Busy,
    RequestRejected,
    AuthenticationRequired,
    InvalidResponse,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct AiFailure {
    pub service: AiServiceIdentity,
    pub class: AiFailureClass,
    pub status: Option<u16>,
    pub detail: String,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiServiceIdentity {
    LanguageAi,
}

impl AiFailure {
    pub fn new(class: AiFailureClass, detail: impl Into<String>) -> Self {
        Self {
            service: AiServiceIdentity::LanguageAi,
            class,
            status: None,
            detail: detail.into(),
        }
    }

    pub fn http(status: u16, detail: impl Into<String>) -> Self {
        let class = match status {
            401 | 403 => AiFailureClass::AuthenticationRequired,
            408 | 504 => AiFailureClass::TransportTimeout,
            429 => AiFailureClass::Busy,
            400 | 422 | 501 => AiFailureClass::RequestRejected,
            502 | 503 => AiFailureClass::Unavailable,
            500..=599 => AiFailureClass::Transient,
            _ => AiFailureClass::Permanent,
        };
        Self {
            service: AiServiceIdentity::LanguageAi,
            class,
            status: Some(status),
            detail: detail.into(),
        }
    }

    pub fn stream_response(error: &Value) -> Self {
        let class = provider_class(error).unwrap_or(AiFailureClass::Permanent);
        Self::new(class, format!("AI provider stream error ({class:?})"))
    }

    pub fn retryable(&self) -> bool {
        matches!(
            self.class,
            AiFailureClass::Transient
                | AiFailureClass::Unavailable
                | AiFailureClass::Busy
                | AiFailureClass::Deadline
                | AiFailureClass::TransportTimeout
        )
    }

    pub fn structured_request_rejected(&self) -> bool {
        matches!(self.status, Some(400 | 422))
    }
}

impl Display for AiFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(&self.detail)
    }
}

impl Error for AiFailure {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_round_trip_preserves_failure_identity_and_policy() {
        for failure in [
            AiFailure::http(400, "schema rejected"),
            AiFailure::http(422, "request rejected"),
            AiFailure::http(503, "service stopped"),
            AiFailure::http(429, "busy"),
            AiFailure::new(AiFailureClass::Cancelled, "cancelled"),
            AiFailure::new(AiFailureClass::Deadline, "timeout"),
            AiFailure::new(AiFailureClass::TransportTimeout, "transport timeout"),
        ] {
            let value = serde_json::to_value(&failure).unwrap();
            assert_eq!(value["service"], "language_ai");
            let restored: AiFailure = serde_json::from_value(value).unwrap();
            assert_eq!(restored, failure);
            assert_eq!(restored.retryable(), failure.retryable());
            assert_eq!(
                restored.structured_request_rejected(),
                matches!(failure.status, Some(400 | 422))
            );
            let bytes = postcard::to_allocvec(&failure).unwrap();
            assert_eq!(postcard::from_bytes::<AiFailure>(&bytes).unwrap(), failure);
        }
    }

    #[test]
    fn provider_codes_preserve_failure_without_message_classification() {
        let failure = AiFailure::stream_response(&serde_json::json!({
            "code": "empty_completion", "message": "private payload"
        }));
        assert_eq!(failure.class, AiFailureClass::EmptyCompletion);
        assert!(!failure.detail.contains("private payload"));
        let unknown = AiFailure::stream_response(&serde_json::json!({
            "message": "empty response; HTTP 429"
        }));
        assert_eq!(unknown.class, AiFailureClass::Permanent);
        assert!(!unknown.retryable());
        let buffered = AiFailure::http_response(
            502,
            r#"{"error":{"code":"empty_completion","message":"empty"}}"#,
            "",
        );
        assert_eq!(buffered.class, AiFailureClass::EmptyCompletion);
        assert_eq!(buffered.status, Some(502));
        let invalid = AiFailure::http_response(
            502,
            r#"{"error":{"code":"invalid_response","message":"schema story_sentences"}}"#,
            "",
        );
        assert_eq!(invalid.class, AiFailureClass::InvalidResponse);
        assert_eq!(invalid.status, Some(502));
        assert!(!invalid.retryable());
        assert!(invalid.detail.starts_with("Invalid AI response"));
        assert!(!invalid.detail.contains("unavailable"));
        let denied = AiFailure::http_response(401, r#"{"error":{"code":"busy"}}"#, "");
        assert_eq!(denied.class, AiFailureClass::AuthenticationRequired);
    }

    #[test]
    fn diagnostics_cannot_trigger_request_fallback_or_retry() {
        let failure = AiFailure::new(
            AiFailureClass::Permanent,
            "HTTP 400 HTTP 422 timed out busy",
        );
        assert!(!failure.structured_request_rejected());
        assert!(!failure.retryable());
        assert!(!AiFailure::new(AiFailureClass::Cancelled, "cancelled").retryable());
        assert!(AiFailure::http(429, "busy").retryable());
        assert!(AiFailure::http(503, "unavailable").retryable());
    }
}

fn provider_class(error: &Value) -> Option<AiFailureClass> {
    let code = error.get("code")?.as_str()?;
    match code {
        "context_length_exceeded" => Some(AiFailureClass::ContextBudget),
        "rate_limit_exceeded" => Some(AiFailureClass::Busy),
        "invalid_api_key" => Some(AiFailureClass::AuthenticationRequired),
        "empty_response" => Some(AiFailureClass::EmptyCompletion),
        "server_error" => Some(AiFailureClass::Transient),
        _ => serde_json::from_value(Value::String(code.to_owned())).ok(),
    }
}

fn status_explanation(status: u16) -> &'static str {
    match status {
        401 | 403 => "AI authentication or access denied",
        404 => "AI endpoint not found; check the /v1/ base URL",
        400 | 422 => "AI request rejected; check the model and provider API compatibility",
        429 => "AI rate limit exceeded",
        502 | 503 => "AI server unavailable",
        500..=599 => "AI server failed",
        _ => "AI request failed",
    }
}

impl AiFailure {
    pub fn http_response(status: u16, body: &str, key: &str) -> Self {
        let mut message = format!("{} (HTTP {})", status_explanation(status), status);
        let mut failure = Self::http(status, "");
        let excerpt: String = body.chars().take(8192).collect();
        if let Ok(payload) = serde_json::from_str::<Value>(&excerpt) {
            let error = &payload["error"];
            if let Some(class) = provider_class(error) {
                match (status, class) {
                    (400 | 422, AiFailureClass::ContextBudget)
                    | (404, AiFailureClass::Unavailable)
                    | (
                        502,
                        AiFailureClass::EmptyCompletion
                        | AiFailureClass::InvalidResponse
                        | AiFailureClass::OutputLimit
                        | AiFailureClass::Transient,
                    )
                    | (503, AiFailureClass::Cancelled) => failure.class = class,
                    _ => {}
                }
            }
            let explanation = match failure.class {
                AiFailureClass::InvalidResponse => Some("Invalid AI response"),
                AiFailureClass::OutputLimit => Some("AI output limit reached"),
                AiFailureClass::EmptyCompletion => Some("AI returned empty content"),
                AiFailureClass::Transient => Some("AI generation failed"),
                AiFailureClass::Cancelled => Some("AI request cancelled"),
                _ => None,
            };
            if let Some(explanation) = explanation {
                message = format!("{explanation} (HTTP {status})");
            }
            let provider_message = error.as_str().or_else(|| error["message"].as_str());
            if let Some(provider_message) = provider_message {
                let safe = provider_message
                    .replace(&['\r', '\n', '\t'][..], " ")
                    .chars()
                    .filter(|character| !character.is_control())
                    .collect::<String>();
                let safe = if !key.is_empty() {
                    safe.replace(key, "[redacted]")
                } else {
                    safe
                };
                let safe = redact_bearer(&safe);
                let safe: String = safe.chars().take(240).collect();
                if !safe.is_empty() {
                    message.push_str(": ");
                    message.push_str(&safe);
                }
            }
            if let Some(code) = error["code"].as_str() {
                let code: String = code
                    .chars()
                    .filter(|character| {
                        character.is_ascii_alphanumeric() || matches!(*character, '_' | '-')
                    })
                    .take(48)
                    .collect();
                if !code.is_empty() && (key.is_empty() || !code.contains(key)) {
                    message.push_str(&format!(" ({code})"));
                }
            }
        }
        failure.detail = message;
        failure
    }
}

fn redact_bearer(input: &str) -> String {
    let mut words = input.split_whitespace().peekable();
    let mut safe = Vec::new();
    while let Some(word) = words.next() {
        if word.eq_ignore_ascii_case("Bearer") {
            safe.push("Bearer".to_owned());
            if words.next().is_some() {
                safe.push("[redacted]".to_owned());
            }
        } else if word.starts_with("sk-") {
            safe.push("[redacted]".to_owned());
        } else {
            safe.push(word.to_owned());
        }
    }
    safe.join(" ")
}
