use super::WordRowError;
use crate::ServiceError;
use thiserror::Error;
use zipeek_db::dictionary::DictionarySchemaError;
use zipeek_db::wasm::{BaseBundleError, DbError as BrowserDbError};
use zipeek_db::word_sets::MemberCheckError;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("Required exercise definition is missing: {0}")]
    MissingExerciseDefinition(String),
    #[error(transparent)]
    Schema(#[from] DictionarySchemaError),
    #[error(transparent)]
    Browser(#[from] BrowserDbError),
    #[error(transparent)]
    Native(#[from] ServiceError),
    #[error(transparent)]
    Bundle(#[from] BaseBundleError),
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
    #[error(transparent)]
    WordSetMembership(#[from] MemberCheckError),
    #[error("Invalid dictionary request: {0}")]
    InvalidRequest(String),
    #[error("Cannot decode dictionary response: {0}")]
    Decode(String),
}
