use crate::GeneratorError;

use std::io::Error as IoError;
use zipeek_db::native::Error as NativeDbError;

use crate::database::DbError;
use crate::database::StatementError;
use crate::import::ImportError;
use crate::llm::classification::ClassificationError;

use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ArtifactError {
    #[error(transparent)]
    Classification(#[from] ClassificationError),
    #[error(transparent)]
    Preparation(#[from] GeneratorError),
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Import(#[from] ImportError),
    #[error("artifact {operation} failed at {path}: {source}")]
    Io {
        operation: &'static str,
        path: PathBuf,
        #[source]
        source: IoError,
    },
    #[error("artifact output {path} already exists; use a fresh output directory")]
    ExistingOutput { path: PathBuf },
    #[error("invalid artifact path: {path}")]
    InvalidPath { path: PathBuf },
    #[error("artifact SQL operation {query} failed: {source}")]
    Query {
        query: String,
        #[source]
        source: NativeDbError,
    },
    #[error("artifact write failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<ArtifactError>,
        rollback: NativeDbError,
    },
    #[error("artifact query {query} returned a NULL or missing result")]
    MissingValue { query: &'static str },
    #[error("artifact JSON serialization failed: {0}")]
    Json(#[from] serde_json::Error),
    #[error("artifact logical content differs after {stage}")]
    LogicalMismatch { stage: &'static str },
    #[error("artifact notice filename is invalid or collides: {name}")]
    InvalidNotice { name: String },
}

impl From<StatementError> for ArtifactError {
    fn from(error: StatementError) -> Self {
        Self::Query {
            query: error.query,
            source: error.source,
        }
    }
}
