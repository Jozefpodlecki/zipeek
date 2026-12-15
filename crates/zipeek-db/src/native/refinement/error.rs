use crate::native::{RowError, StatementError, TransactionFailure};
use crate::refinement::RefinementError;
use thiserror::Error;
use zipeek_data_protocol::visual::VisualError;

#[derive(Debug, Error)]
pub enum NativeRefinementError {
    #[error("Invalid refinement operation: {0}")]
    Invalid(String),
    #[error("The lexical entry or job changed; reload its current revision")]
    Conflict,
    #[error("Authored lexical content is protected")]
    Protected,
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error(transparent)]
    Row(#[from] RowError),
    #[error("Refinement JSON conversion failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Transaction(#[from] Box<TransactionFailure<NativeRefinementError>>),
}

impl From<NativeRefinementError> for RefinementError {
    fn from(error: NativeRefinementError) -> Self {
        match error {
            NativeRefinementError::Invalid(message) => Self::Invalid(message),
            NativeRefinementError::Conflict => Self::Conflict,
            NativeRefinementError::Protected => Self::Protected,
            NativeRefinementError::Row(RowError::Limit(_)) => Self::Invalid("refinement result exceeds its bound".into()),
            NativeRefinementError::Row(RowError::NullRow) => Self::Invalid("null refinement result".into()),
            NativeRefinementError::Row(RowError::Json(error)) | NativeRefinementError::Json(error) => Self::Invalid(error.to_string()),
            error => Self::Database(error.to_string()),
        }
    }
}

pub fn invalid(error: impl ToString) -> NativeRefinementError {
    NativeRefinementError::Invalid(error.to_string())
}

impl From<VisualError> for NativeRefinementError {
    fn from(error: VisualError) -> Self {
        match error {
            VisualError::Stale(_) => Self::Conflict,
            error => invalid(error),
        }
    }
}
