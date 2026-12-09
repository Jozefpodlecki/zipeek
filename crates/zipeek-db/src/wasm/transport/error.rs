use zipeek_browser::js_interop::JsInteropError;
use thiserror::Error;

use super::super::{
    CryptoError, http::HttpError, manifest::DictionaryManifestError,
};

#[derive(Debug, Error)]
pub enum AssetIntegrityError {
    #[error("{operation}: Size mismatch for {path} (expected {expected} bytes, got {actual})")]
    SizeMismatch {
        operation: &'static str,
        path: String,
        expected: u64,
        actual: u64,
    },
    #[error("{operation}: Checksum mismatch for {path}")]
    ChecksumMismatch {
        operation: &'static str,
        path: String,
    },
    #[error(transparent)]
    Crypto(#[from] CryptoError),
}

#[derive(Debug, Error)]
pub enum DecompressionError {
    #[error("{0}")]
    Blob(#[source] JsInteropError),
    #[error("{0}")]
    Decoder(#[source] JsInteropError),
    #[error("{0}")]
    Stream(#[source] JsInteropError),
    #[error("{0}")]
    Read(#[source] JsInteropError),
}

#[derive(Debug, Error)]
pub enum DictionaryTransportError {
    #[error("{0}")]
    AssetUrl(#[source] JsInteropError),
    #[error("Invalid dictionary manifest: {0}")]
    ManifestJson(#[source] serde_json::Error),
    #[error("Dictionary manifest validation failed: {0}")]
    Manifest(#[from] DictionaryManifestError),
    #[error(transparent)]
    Http(#[from] HttpError),
    #[error(transparent)]
    Integrity(#[from] AssetIntegrityError),
    #[error(transparent)]
    Decompression(#[from] DecompressionError),
}
