use crate::EvidenceError;

use super::bundle::BaseBundleError;

use thiserror::Error;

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
    #[error("DuckDB operation timed out: {0}")]
    Timeout(String),
    #[error("DuckDB shutdown failed: {0}")]
    Shutdown(String),
}

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    SentenceBank(#[from] crate::sentence_bank::SentenceBankError),
    #[error(transparent)]
    BrowserLock(#[from] super::browser_lock::BrowserLockError),
    #[error(transparent)]
    PersonalDatabase(#[from] super::personal_storage::PersonalDatabaseError),
    #[error(transparent)]
    PersonalHistory(#[from] super::personal_history::PersonalHistoryError),
    #[error(transparent)]
    Snapshot(#[from] super::personal_history::SnapshotError),
    #[error(transparent)]
    DuckDb(#[from] DuckDbError),
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error(transparent)]
    Interop(#[from] super::js_interop::JsInteropError),
    #[error("{operation}: {message}")]
    Operation {
        operation: &'static str,
        message: String,
    },
    #[error("Cannot decode database response: {0}")]
    Decode(String),
    #[error(transparent)]
    Transaction(#[from] super::duckdb_api::TransactionError),
    #[error(transparent)]
    Prepared(#[from] super::duckdb_api::PreparedError),
    #[error(transparent)]
    Transport(#[from] super::transport::DictionaryTransportError),
    #[error(transparent)]
    Bundle(#[from] BaseBundleError),
}

pub(super) fn js_error(operation: &'static str, value: wasm_bindgen::JsValue) -> DbError {
    super::js_interop::JsInteropError::new(operation, value).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duckdb_error_is_retained_at_public_boundary() {
        let error = DbError::from(DuckDbError::Query("syntax".into()));
        assert!(error.to_string().contains("syntax"));
    }
}
