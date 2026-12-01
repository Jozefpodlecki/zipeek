use crate::EvidenceError;

use super::bundle::BaseBundleError;
use super::manifest::DictionaryManifestError;

use js_sys::Reflect;

use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Debug, Error)]
pub enum DuckDbError {
    #[error("DuckDB module loading failed: {0}")]
    Module(String),
    #[error("DuckDB bundle selection failed: {0}")]
    BundleSelection(String),
    #[error("DuckDB initialization failed: {0}")]
    Initialization(String),
    #[error("DuckDB connection failed: {0}")]
    Connection(String),
    #[error("DuckDB query failed: {0}")]
    Query(String),
    #[error("DuckDB statement cleanup failed: {0}")]
    StatementCleanup(String),
    #[error("DuckDB query and cleanup failed: query: {query}; cleanup: {cleanup}")]
    QueryAndCleanup { query: String, cleanup: String },
    #[error("DuckDB operation timed out: {0}")]
    Timeout(String),
    #[error("DuckDB shutdown failed: {0}")]
    Shutdown(String),
}

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    DuckDb(#[from] DuckDbError),
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error("{operation}: {message}")]
    Operation {
        operation: &'static str,
        message: String,
    },
    #[error("Cannot decode database response: {0}")]
    Decode(String),
    #[error("DuckDB connection cannot begin a transaction while active or unusable")]
    TransactionUnavailable,
    #[error("Failed to begin DuckDB transaction: {source}")]
    TransactionBegin { source: Box<DbError> },
    #[error("Failed to commit DuckDB transaction: {source}")]
    TransactionCommit { source: Box<DbError> },
    #[error("Failed to roll back DuckDB transaction: {source}")]
    TransactionRollback { source: Box<DbError> },
    #[error("Transaction failed: {operation}; rollback also failed: {rollback}")]
    TransactionCleanup {
        operation: Box<DbError>,
        rollback: Box<DbError>,
    },
    #[error(transparent)]
    Manifest(#[from] DictionaryManifestError),
    #[error(transparent)]
    Bundle(#[from] BaseBundleError),
}

pub(super) fn js_error(operation: &'static str, value: JsValue) -> DbError {
    let message = Reflect::get(&value, &"message".into())
        .ok()
        .and_then(|message| message.as_string())
        .or_else(|| value.as_string())
        .unwrap_or_else(|| format!("{value:?}"));
    DbError::Operation { operation, message }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duckdb_error_preserves_both_failure_phases() {
        let error = DbError::from(DuckDbError::QueryAndCleanup {
            query: "syntax".into(),
            cleanup: "worker disconnected".into(),
        });
        assert!(error.to_string().contains("syntax"));
        assert!(error.to_string().contains("worker disconnected"));
    }
}
