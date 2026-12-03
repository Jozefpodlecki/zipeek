use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error(transparent)]
    Browser(#[from] zipeek_db::wasm::DbError),
    #[error(transparent)]
    Native(#[from] zipeek_services::ServiceError),
    #[error(transparent)]
    Bundle(#[from] zipeek_db::wasm::BaseBundleError),
    #[error("Dictionary is not ready; wait for readiness or retry initialization")]
    NotReady,
    #[error("{operation}: {message}")]
    Operation {
        operation: &'static str,
        message: String,
    },
    #[error("Invalid dictionary row {id}: {message}")]
    InvalidRow { id: i32, message: String },
    #[error("Cannot decode dictionary response: {0}")]
    Decode(String),
}

