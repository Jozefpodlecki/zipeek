use thiserror::Error;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum DocumentError {
    #[error("Document asset base is unavailable")]
    MissingBase,
    #[error("Invalid document URL: {0}")]
    InvalidUrl(String),
    #[error("Invalid document path: {0}")]
    InvalidPath(String),
    #[error("Document request failed ({path}): {details}")]
    Request { path: String, details: String },
    #[error("Document not found: {0}")]
    NotFound(String),
    #[error("Document request returned HTTP {status}: {path}")]
    Http { status: u16, path: String },
    #[error("Invalid document response ({path}): {details}")]
    Decode { path: String, details: String },
}
