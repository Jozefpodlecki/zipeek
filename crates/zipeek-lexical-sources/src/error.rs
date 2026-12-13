use std::io::Error as IoError;
#[derive(Debug, thiserror::Error)]
pub enum SourceError {
    #[error("Lexical query must contain 1–128 characters and no control characters")]
    InvalidQuery,
    #[error("This lexical source is disabled")]
    Disabled,
    #[error("The Kaikki JSONL source is not configured or is missing")]
    MissingSource,
    #[error("Kaikki source changed during indexing or lookup; prepare the index again")]
    SourceChanged,
    #[error("The Kaikki index is missing or incomplete; prepare it first")]
    MissingIndex,
    #[error("Another process is preparing this index or cache")]
    Busy,
    #[error("No fresh permitted cached response is available")]
    CacheMiss,
    #[error("The source response or index exceeded a supported safety limit: {0}")]
    Limit(&'static str),
    #[error("Invalid source data: {0}")]
    InvalidData(String),
    #[error("Remote lexical provider returned HTTP {0}")]
    Http(u16),
    #[error("Remote lexical provider returned error code {0}")]
    Provider(i64),
    #[error("Remote lexical provider is rate limited; retry after {0} seconds")]
    RateLimited(u64),
    #[error("Lexical source worker failed: {0}")]
    Worker(String),
    #[error(transparent)]
    Io(#[from] IoError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("Lexical provider request failed: {0}")]
    Transport(reqwest::Error),
}

impl From<reqwest::Error> for SourceError {
    fn from(error: reqwest::Error) -> Self {
        Self::Transport(error.without_url())
    }
}

impl SourceError {
    pub fn diagnostic_kind(&self) -> &'static str {
        match self {
            Self::InvalidQuery => "invalid_query",
            Self::Disabled => "disabled",
            Self::MissingSource => "missing_source",
            Self::SourceChanged | Self::MissingIndex => "index_unavailable",
            Self::Busy => "busy",
            Self::CacheMiss => "cache_miss",
            Self::Limit(_) => "limit",
            Self::InvalidData(_) | Self::Json(_) => "invalid_response",
            Self::Http(401 | 403) => "access_denied",
            Self::Http(429) | Self::RateLimited(_) => "rate_limited",
            Self::Http(_) | Self::Provider(_) => "provider_error",
            Self::Transport(error) if error.is_timeout() => "network_timeout",
            Self::Transport(_) => "network_error",
            Self::Worker(_) | Self::Io(_) => "local_error",
        }
    }
}
