use serde_json::Value;
use std::{error::Error, fmt};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AiFailureClass {
    Transient,
    Permanent,
    Cancelled,
    Deadline,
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
            408 | 504 => AiFailureClass::Deadline,
            429 => AiFailureClass::Busy,
            400 | 422 => AiFailureClass::RequestRejected,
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

    pub fn retryable(&self) -> bool {
        matches!(
            self.class,
            AiFailureClass::Transient
                | AiFailureClass::Unavailable
                | AiFailureClass::Busy
                | AiFailureClass::Deadline
        )
    }

    pub fn structured_request_rejected(&self) -> bool {
        matches!(self.status, Some(400 | 422))
    }

    pub fn user_message(&self) -> &'static str {
        match self.class {
            AiFailureClass::Cancelled => "AI request cancelled.",
            AiFailureClass::Deadline => "The AI response timed out. Try again.",
            AiFailureClass::Busy => "The AI service is busy. Try again shortly.",
            AiFailureClass::Unavailable | AiFailureClass::Transient => {
                "The AI service is unavailable. Check the service in Settings and try again."
            }
            AiFailureClass::AuthenticationRequired => {
                "AI access was denied. Check your credentials in Settings."
            }
            AiFailureClass::RequestRejected => {
                "The AI provider rejected this request. Check the selected model and its capabilities in Settings."
            }
            AiFailureClass::OutputLimit => {
                "The AI response reached its output limit. Try a smaller request."
            }
            AiFailureClass::ContextBudget => {
                "This request exceeds the AI model's context capacity. Try a smaller request."
            }
            AiFailureClass::EmptyCompletion | AiFailureClass::InvalidResponse => {
                "The AI returned an unusable response. Try again or choose another model."
            }
            AiFailureClass::Permanent => {
                "The AI request could not be completed. Check the AI configuration in Settings."
            }
        }
    }
}

impl fmt::Display for AiFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.detail)
    }
}

impl Error for AiFailure {}

#[cfg(test)]
mod tests {
    use super::{AiFailure, AiFailureClass};

    #[test]
    fn wire_round_trip_preserves_failure_identity_and_policy() {
        for failure in [
            AiFailure::http(400, "schema rejected"),
            AiFailure::http(422, "request rejected"),
            AiFailure::http(503, "service stopped"),
            AiFailure::http(429, "busy"),
            AiFailure::new(AiFailureClass::Cancelled, "cancelled"),
            AiFailure::new(AiFailureClass::Deadline, "timeout"),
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

fn status_explanation(status: u16) -> &'static str {
    match status {
        401 | 403 => "AI authentication or access denied",
        404 => "AI endpoint not found; check the /v1/ base URL",
        400 | 422 => "AI request rejected; check the model and provider API compatibility",
        429 => "AI rate limit exceeded",
        500..=599 => "AI server unavailable",
        _ => "AI request failed",
    }
}

impl AiFailure {
    pub fn http_response(status: u16, body: &str, key: &str) -> Self {
        let mut message = format!("{} (HTTP {})", status_explanation(status), status);
        let excerpt: String = body.chars().take(8192).collect();
        if let Ok(payload) = serde_json::from_str::<Value>(&excerpt) {
            let error = &payload["error"];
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
        Self::http(status, message)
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
