use serde::Serialize;
use std::io::Error as IoError;
use std::result;
use thiserror::Error;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DownloadError {
    #[error("Another download or installation is already running")]
    Busy,
    #[error(
        "Timed out waiting for model access; another model operation is still running. Try Start again when it finishes"
    )]
    ModelAccessTimeout,
    #[error("Download cancelled")]
    Cancelled,
    #[error("{0}")]
    Invalid(String),
    #[error("File operation failed: {0}")]
    Io(String),
    #[error("Download request failed: {0}")]
    Network(String),
}

impl From<IoError> for DownloadError {
    fn from(value: IoError) -> Self {
        Self::Io(value.to_string())
    }
}

impl From<reqwest::Error> for DownloadError {
    fn from(value: reqwest::Error) -> Self {
        Self::Network(value.without_url().to_string())
    }
}

pub type Result<T> = result::Result<T, DownloadError>;
