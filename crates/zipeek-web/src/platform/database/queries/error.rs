use super::WordRowError;
use thiserror::Error;
use zipeek_db::dictionary::DictionarySchemaError;

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    Schema(#[from] DictionarySchemaError),
    #[error(transparent)]
    Browser(#[from] zipeek_db::wasm::DbError),
    #[error(transparent)]
    Native(#[from] zipeek_services::ServiceError),
    #[error(transparent)]
    Bundle(#[from] zipeek_db::wasm::BaseBundleError),
    #[error("Dictionary full-text search unavailable: {0}")]
    SearchUnavailable(String),
    #[error("Dictionary is not ready; wait for readiness or retry initialization")]
    NotReady,
    #[error("{operation}: {message}")]
    Operation {
        operation: &'static str,
        message: String,
    },
    #[error("Invalid dictionary row {id}: {source}")]
    InvalidRow {
        id: u32,
        #[source]
        source: WordRowError,
    },
    #[error("Invalid dictionary request: {0}")]
    InvalidRequest(String),
    #[error("Cannot decode dictionary response: {0}")]
    Decode(String),
}
