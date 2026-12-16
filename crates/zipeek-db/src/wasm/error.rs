use super::duckdb_api::PreparedError;
use super::personal_history::PersonalHistoryError;
use super::personal_history::SnapshotError;
use super::transport::DictionaryTransportError;
use super::{duckdb_api::TransactionError, personal_storage::PersonalDatabaseError};
use crate::EvidenceError;
use crate::sentence_bank::SentenceBankError;

use super::{bundle::BaseBundleError, is_memory_trap};
use zipeek_browser::{js_interop::JsInteropError, storage::BrowserLockError};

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
    #[error("Required exercise definition is missing: {0}")]
    MissingExerciseDefinition(String),
    #[error(transparent)]
    SentenceBank(#[from] SentenceBankError),
    #[error(transparent)]
    BrowserLock(#[from] BrowserLockError),
    #[error(transparent)]
    PersonalDatabase(#[from] PersonalDatabaseError),
    #[error(transparent)]
    PersonalHistory(#[from] PersonalHistoryError),
    #[error(transparent)]
    Snapshot(#[from] SnapshotError),
    #[error(transparent)]
    DuckDb(#[from] DuckDbError),
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error(transparent)]
    Interop(#[from] JsInteropError),
    #[error("{operation}: {message}")]
    Operation {
        operation: &'static str,
        message: String,
    },
    #[error("Cannot decode database response: {0}")]
    Decode(String),
    #[error(transparent)]
    Transaction(#[from] TransactionError),
    #[error(transparent)]
    Prepared(#[from] PreparedError),
    #[error("Arrow learning import failed: {0}")]
    ArrowImport(#[source] Box<DbError>),
    #[error(transparent)]
    Transport(#[from] DictionaryTransportError),
    #[error(transparent)]
    Bundle(#[from] BaseBundleError),
}

impl DbError {
    pub(super) fn is_arrow_import_failure(&self) -> bool {
        match self {
            Self::ArrowImport(_) => true,
            Self::Transaction(TransactionError::Cleanup { operation, .. }) => {
                operation.is_arrow_import_failure()
            }
            Self::PersonalDatabase(PersonalDatabaseError::OperationAndCleanup {
                operation,
                ..
            }) => operation.is_arrow_import_failure(),
            _ => false,
        }
    }

    pub(super) fn is_memory_trap(&self) -> bool {
        fn transaction_trap(error: &TransactionError) -> bool {
            match error {
                TransactionError::Begin(cause)
                | TransactionError::Commit(cause)
                | TransactionError::Rollback(cause) => is_memory_trap(cause),
                TransactionError::Cleanup {
                    operation,
                    rollback,
                } => operation.is_memory_trap() || transaction_trap(rollback),
                TransactionError::Unavailable => false,
            }
        }
        match self {
            Self::Interop(error) => is_memory_trap(error),
            Self::ArrowImport(error) => error.is_memory_trap(),
            Self::Prepared(error) => error.is_memory_trap(),
            Self::Transaction(error) => transaction_trap(error),
            Self::PersonalDatabase(error) => match error {
                PersonalDatabaseError::Initialization(cause)
                | PersonalDatabaseError::Connection(cause)
                | PersonalDatabaseError::Cleanup(cause) => cause.is_memory_trap(),
                PersonalDatabaseError::OperationAndCleanup { operation, cleanup } => {
                    operation.is_memory_trap() || cleanup.is_memory_trap()
                }
            },
            _ => false,
        }
    }
}

pub(super) fn js_error(operation: &'static str, value: wasm_bindgen::JsValue) -> DbError {
    JsInteropError::new(operation, value).into()
}

#[cfg(test)]
mod tests {
    use super::super::personal_storage::PersonalDatabaseError;

    use super::*;

    #[test]
    fn arrow_import_failure_survives_session_cleanup_wrapper() {
        let error = DbError::from(PersonalDatabaseError::OperationAndCleanup {
            operation: Box::new(DbError::ArrowImport(Box::new(DbError::Decode(
                "stage failed".into(),
            )))),
            cleanup: Box::new(DbError::Decode("cleanup failed".into())),
        });
        assert!(error.is_arrow_import_failure());
        assert!(!error.is_memory_trap());
        assert!(error.to_string().contains("stage failed"));
    }

    #[test]
    fn duckdb_error_is_retained_at_public_boundary() {
        let error = DbError::from(DuckDbError::Query("syntax".into()));
        assert!(error.to_string().contains("syntax"));
    }
}
