use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DownloadError {
    #[error("Another download or installation is already running")]
    Busy,
    #[error("Download cancelled")]
    Cancelled,
    #[error("{0}")]
    Invalid(String),
    #[error("File operation failed: {0}")]
    Io(String),
    #[error("Download request failed: {0}")]
    Network(String),
}

impl From<std::io::Error> for DownloadError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<reqwest::Error> for DownloadError {
    fn from(value: reqwest::Error) -> Self {
        Self::Network(value.without_url().to_string())
    }
}

pub type Result<T> = std::result::Result<T, DownloadError>;
