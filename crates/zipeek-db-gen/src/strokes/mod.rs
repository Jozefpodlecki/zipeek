use thiserror::Error;
use zipeek_assets::{
    inputs::VerifiedInputs,
    strokes::{StrokeSource, StrokeSourceError},
};
use zipeek_db::native::Connection;
use zipeek_db::native::{Error as NativeError, StatementError};

mod queries;
mod repository;
use repository::StrokeRepository;

#[derive(Debug, Error)]
pub enum StrokeImportError {
    #[error(transparent)]
    Source(#[from] StrokeSourceError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] NativeError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("Hanzi Writer insertion failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<StrokeImportError>,
        rollback: NativeError,
    },
}

pub fn import_strokes(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<usize, StrokeImportError> {
    let source = inputs
        .source("hanzi-writer")
        .ok_or(StrokeSourceError::MissingSource)?;
    let digest = zipeek_assets::sha256_hex(source.file().bytes());
    let source = StrokeSource::open(source.file().path(), source.file().bytes())?;
    let count = StrokeRepository::new(connection).insert_stream(
        &source.identity.source_id(),
        &source.identity.revision,
        &digest,
        &source.identity.provenance_url(),
        source.records()?,
    )?;
    tracing::info!(count, "Hanzi Writer characters imported");
    Ok(count)
}

#[cfg(test)]
mod tests;
