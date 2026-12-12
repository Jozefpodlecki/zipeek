use thiserror::Error;
use zipeek_browser::static_assets::AssetError;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum DocumentError {
    #[error("Invalid document path: {0}")]
    InvalidPath(String),
    #[error("Document request failed ({path}): {source}")]
    Request {
        path: String,
        #[source]
        source: AssetError,
    },
    #[error("Document not found: {0}")]
    NotFound(String),
    #[error("Document request returned HTTP {status}: {path}")]
    Http { status: u16, path: String },
    #[error("Invalid document response ({path}): {details}")]
    Decode { path: String, details: String },
}
