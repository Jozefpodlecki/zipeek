use serde_json::Value;
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use zipeek_ai_protocol::tool_calling::ToolContractError;

#[derive(Debug)]
pub enum AiClientError {
    Message(String),
    Http {
        status: u16,
        detail: String,
    },
    Transport(reqwest::Error),
    EmptyToolCompletion,
    Cancelled,
    Deadline,
    OutputLimit,
    ContextBudget,
    Contract(ToolContractError),
    Json(serde_json::Error),
    ToolRound {
        round: usize,
        source: Box<AiClientError>,
    },
    ToolHandler {
        name: String,
        source: Box<AiClientError>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AiFailureClass {
    Transient,
    Permanent,
    Cancelled,
    Deadline,
    OutputLimit,
    ContextBudget,
    EmptyCompletion,
}

impl Display for AiClientError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Message(message)
            | Self::Http {
                detail: message, ..
            } => message.fmt(formatter),
            Self::Transport(source) => {
                write!(
                    formatter,
                    "AI transport failed: {source} (timeout={}",
                    source.is_timeout()
                )?;
                let mut cause = StdError::source(source);
                while let Some(error) = cause {
                    if let Some(io) = error.downcast_ref::<std::io::Error>() {
                        write!(
                            formatter,
                            ", io_kind={:?}, os_error={:?}",
                            io.kind(),
                            io.raw_os_error()
                        )?;
                        break;
                    }
                    cause = error.source();
                }
                formatter.write_str(")")
            }
            Self::EmptyToolCompletion => {
                formatter.write_str("AI tool completion returned no final text or tool calls")
            }
            Self::Cancelled => formatter.write_str("AI execution cancelled"),
            Self::Deadline => formatter.write_str("AI execution exceeded its deadline"),
            Self::OutputLimit => {
                formatter.write_str("AI stopped because its output token limit was reached")
            }
            Self::ContextBudget => formatter
                .write_str("AI context cannot accommodate input, output and safety reserves"),
            Self::Contract(source) => write!(formatter, "AI tool contract: {source}"),
            Self::Json(source) => write!(formatter, "AI returned malformed JSON: {source}"),
            Self::ToolRound { round, source } => write!(formatter, "tool round {round}: {source}"),
            Self::ToolHandler { name, source } => write!(formatter, "tool {name}: {source}"),
        }
    }
}

impl StdError for AiClientError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Transport(source) => Some(source),
            Self::Contract(source) => Some(source),
            Self::Json(source) => Some(source),
            Self::ToolRound { source, .. } | Self::ToolHandler { source, .. } => {
                Some(source.as_ref())
            }
            _ => None,
        }
    }
}

impl AiClientError {
    pub(super) fn empty_tool_completion() -> Self {
        Self::EmptyToolCompletion
    }

    pub fn is_empty_tool_completion(&self) -> bool {
        matches!(self, Self::EmptyToolCompletion)
    }

    pub fn class(&self) -> AiFailureClass {
        match self {
            Self::Http {
                status: 408 | 429 | 500..=599,
                ..
            } => AiFailureClass::Transient,
            Self::Transport(source) if source.is_timeout() => AiFailureClass::Deadline,
            Self::Transport(source) if source.is_builder() => AiFailureClass::Permanent,
            Self::Transport(_) => AiFailureClass::Transient,
            Self::Cancelled => AiFailureClass::Cancelled,
            Self::Deadline => AiFailureClass::Deadline,
            Self::OutputLimit => AiFailureClass::OutputLimit,
            Self::ContextBudget => AiFailureClass::ContextBudget,
            Self::EmptyToolCompletion => AiFailureClass::EmptyCompletion,
            Self::ToolRound { source, .. } | Self::ToolHandler { source, .. } => source.class(),
            Self::Message(_) | Self::Http { .. } | Self::Contract(_) | Self::Json(_) => {
                AiFailureClass::Permanent
            }
        }
    }
}

fn status_explanation(status: reqwest::StatusCode) -> &'static str {
    match status.as_u16() {
        401 | 403 => "AI authentication or access denied",
        404 => "AI endpoint not found; check the /v1/ base URL",
        400 | 422 => "AI request rejected; check the model and provider API compatibility",
        429 => "AI rate limit exceeded",
        500..=599 => "AI server unavailable",
        _ => "AI request failed",
    }
}

pub(super) fn http_failure(status: reqwest::StatusCode, body: &str, key: &str) -> AiClientError {
    let mut message = format!("{} (HTTP {})", status_explanation(status), status.as_u16());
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
    AiClientError::Http {
        status: status.as_u16(),
        detail: message,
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

pub(super) fn request_error(error: reqwest::Error) -> AiClientError {
    AiClientError::Transport(error.without_url())
}

#[cfg(test)]
mod tests {
    use super::{AiClientError, AiFailureClass, http_failure};
    use std::error::Error;

    #[test]
    fn provider_errors_are_bounded_and_redacted() {
        let error = http_failure(
            reqwest::StatusCode::BAD_REQUEST,
            r#"{"error":{"message":"Bearer sk-secret-12345678 exceeded context length","code":"context_length_exceeded"}}"#,
            "sk-secret-12345678",
        );
        assert!(error.to_string().contains("HTTP 400"));
        assert!(error.to_string().contains("context_length_exceeded"));
        assert!(!error.to_string().contains("sk-secret-12345678"));
        assert!(
            !http_failure(reqwest::StatusCode::BAD_REQUEST, "<html>secret</html>", "")
                .to_string()
                .contains("secret")
        );
    }

    #[test]
    fn tool_context_preserves_sources_and_typed_retry_policy() {
        let error = AiClientError::ToolRound {
            round: 2,
            source: Box::new(AiClientError::Http {
                status: 429,
                detail: "rate limit".into(),
            }),
        };
        assert_eq!(error.class(), AiFailureClass::Transient);
        assert!(error.source().is_some());
        assert_eq!(
            AiClientError::OutputLimit.class(),
            AiFailureClass::OutputLimit
        );
        assert_eq!(AiClientError::Cancelled.class(), AiFailureClass::Cancelled);
        assert_eq!(
            AiClientError::Http {
                status: 403,
                detail: "denied".into()
            }
            .class(),
            AiFailureClass::Permanent
        );
    }
}
