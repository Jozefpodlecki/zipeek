use std::{error::Error, fmt, str::Utf8Error};
use wasm_bindgen::JsValue;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HttpStage {
    Cancellation,
    Fetch,
    Headers,
    Body,
}

impl fmt::Display for HttpStage {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Cancellation => "create request cancellation",
            Self::Fetch => "fetch resource",
            Self::Headers => "read response headers",
            Self::Body => "read response body",
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HttpError {
    InvalidUrl,
    Cancelled,
    Status(u16),
    TooLarge { limit: usize },
    InvalidResponse,
    InvalidEncoding(Utf8Error),
    Browser { stage: HttpStage, details: String },
}

impl HttpError {
    pub(super) fn browser(stage: HttpStage, error: JsValue) -> Self {
        Self::Browser {
            stage,
            details: error.as_string().unwrap_or_else(|| format!("{error:?}")),
        }
    }
}

impl fmt::Display for HttpError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl => formatter.write_str("Invalid resource URL"),
            Self::Cancelled => formatter.write_str("Request cancelled"),
            Self::Status(status) => write!(formatter, "HTTP status {status}"),
            Self::TooLarge { limit } => write!(formatter, "Response exceeds {limit} bytes"),
            Self::InvalidResponse => formatter.write_str("Invalid HTTP response"),
            Self::InvalidEncoding(error) => write!(formatter, "Invalid response UTF-8: {error}"),
            Self::Browser { stage, details } => write!(formatter, "Could not {stage}: {details}"),
        }
    }
}

impl Error for HttpError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidEncoding(error) => Some(error),
            _ => None,
        }
    }
}
