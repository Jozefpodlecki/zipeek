use reqwest::Error as ReqwestError;
use reqwest::StatusCode;
use serde_json::Error as SerdeJsonError;
use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::io::Error as IoError;
use zipeek_ai_protocol::tool_calling::ToolContractError;

#[derive(Debug)]
pub enum AiClientError {
    Message(String),
    Provider(AiFailure),
    Transport(ReqwestError),
    EmptyToolCompletion,
    EmptyTextCompletion {
        reasoning_chars: usize,
    },
    Cancelled,
    Deadline,
    OutputLimit,
    ContextBudget,
    Contract(ToolContractError),
    Json(SerdeJsonError),
    ToolRound {
        round: usize,
        source: Box<AiClientError>,
    },
    ToolHandler {
        name: String,
        source: Box<AiClientError>,
    },
}

pub use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};

impl Display for AiClientError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::Message(message) => message.fmt(formatter),
            Self::Provider(failure) => Display::fmt(failure, formatter),
            Self::Transport(source) => {
                write!(
                    formatter,
                    "AI transport failed: {source} (timeout={}",
                    source.is_timeout()
                )?;
                let mut cause = StdError::source(source);
                while let Some(error) = cause {
                    if let Some(io) = error.downcast_ref::<IoError>() {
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
            Self::EmptyTextCompletion { reasoning_chars } => write!(
                formatter,
                "AI returned no text response (finish_reason=stop, reasoning_chars={reasoning_chars})"
            ),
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
            Self::Provider(failure) => Some(failure),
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
    pub fn failure(&self) -> AiFailure {
        match self {
            Self::Provider(failure) => failure.clone(),
            Self::ToolRound { source, .. } | Self::ToolHandler { source, .. } => {
                let mut failure = source.failure();
                failure.detail = self.to_string();
                failure
            }
            _ => AiFailure::new(self.class(), self.to_string()),
        }
    }
    pub(super) fn empty_tool_completion() -> Self {
        Self::EmptyToolCompletion
    }

    pub fn is_empty_tool_completion(&self) -> bool {
        matches!(self, Self::EmptyToolCompletion)
            || matches!(self, Self::Provider(failure) if failure.class == AiFailureClass::EmptyCompletion)
    }

    pub fn class(&self) -> AiFailureClass {
        match self {
            Self::Provider(failure) => failure.class,
            Self::Transport(source) if source.is_timeout() => AiFailureClass::TransportTimeout,
            Self::Transport(source) if source.is_builder() => AiFailureClass::Permanent,
            Self::Transport(_) => AiFailureClass::Unavailable,
            Self::Cancelled => AiFailureClass::Cancelled,
            Self::Deadline => AiFailureClass::Deadline,
            Self::OutputLimit => AiFailureClass::OutputLimit,
            Self::ContextBudget => AiFailureClass::ContextBudget,
            Self::EmptyToolCompletion | Self::EmptyTextCompletion { .. } => {
                AiFailureClass::EmptyCompletion
            }
            Self::ToolRound { source, .. } | Self::ToolHandler { source, .. } => source.class(),
            Self::Json(_) => AiFailureClass::InvalidResponse,
            Self::Message(_) | Self::Contract(_) => AiFailureClass::Permanent,
        }
    }
}

pub(super) fn http_failure(status: StatusCode, body: &str, key: &str) -> AiClientError {
    AiClientError::Provider(AiFailure::http_response(status.as_u16(), body, key))
}

pub(super) fn request_error(error: ReqwestError) -> AiClientError {
    AiClientError::Transport(error.without_url())
}

#[cfg(test)]
mod tests {
    use reqwest::StatusCode;

    use super::*;
    use std::error::Error;

    #[test]
    fn provider_errors_are_bounded_and_redacted() {
        let error = http_failure(
            StatusCode::BAD_REQUEST,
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
            source: Box::new(AiClientError::Provider(AiFailure::http(429, "rate limit"))),
        };
        assert_eq!(error.class(), AiFailureClass::Busy);
        assert!(error.source().is_some());
        assert_eq!(
            AiClientError::OutputLimit.class(),
            AiFailureClass::OutputLimit
        );
        assert_eq!(AiClientError::Cancelled.class(), AiFailureClass::Cancelled);
        assert_eq!(
            AiClientError::Provider(AiFailure::http(403, "denied")).class(),
            AiFailureClass::AuthenticationRequired
        );
    }

    #[tokio::test]
    async fn transport_timeout_is_distinct_from_session_deadline_through_tool_context() {
        use std::time::Duration;
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let client = reqwest::Client::builder().timeout(Duration::from_millis(25)).build().unwrap();
        let request = client.get(format!("http://{address}/")).send();
        let (result, accepted) = tokio::join!(request, listener.accept());
        let _socket = accepted.unwrap();
        let error = AiClientError::ToolRound {
            round: 2,
            source: Box::new(request_error(result.unwrap_err())),
        };
        assert_eq!(error.class(), AiFailureClass::TransportTimeout);
        assert!(error.failure().retryable());
        assert!(error.to_string().contains("timeout=true"));
        assert_eq!(AiClientError::Deadline.class(), AiFailureClass::Deadline);
        assert_ne!(error.class(), AiClientError::Deadline.class());
    }
}
