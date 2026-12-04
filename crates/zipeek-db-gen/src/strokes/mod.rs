use std::{
    io,
    path::{Path, PathBuf},
};

use thiserror::Error;
use zipeek_db::native::Connection;

use crate::inputs::VerifiedInputs;

mod domain;
mod queries;
mod repository;
mod source;

pub use crate::git_objects::GitObjectError;
use domain::{HanziCharacter, StrokeRecord};
pub use domain::{SourceFile, SourceIndex};
use repository::StrokeRepository;
use source::StrokeSource;

#[derive(Debug, Error)]
pub enum StrokeImportError {
    #[error("Missing verified Hanzi Writer input")]
    MissingSource,
    #[error("Invalid Hanzi Writer data: {0}")]
    Invalid(String),
    #[error("Could not read Hanzi Writer notice {path}: {source}")]
    NoticeRead { path: PathBuf, source: io::Error },
    #[error("Hanzi Writer checksum mismatch: {path}")]
    Checksum { path: String },
    #[error(transparent)]
    Git(#[from] GitObjectError),
    #[error("Could not read pinned Hanzi Writer blob {path}: {source}")]
    BlobRead {
        path: String,
        source: GitObjectError,
    },
    #[error(transparent)]
    Input(#[from] crate::inputs::InputError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] zipeek_db::native::Error),
    #[error("Hanzi Writer insertion failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<StrokeImportError>,
        rollback: zipeek_db::native::Error,
    },
}

pub fn import_strokes(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<usize, StrokeImportError> {
    let source = inputs
        .source("hanzi-writer")
        .ok_or(StrokeImportError::MissingSource)?;
    let digest = crate::sha256_hex(source.file().bytes());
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

pub fn prepare_source(manifest: &Path) -> Result<usize, StrokeImportError> {
    let file = crate::inputs::verify_source_index(manifest, "hanzi-writer")?
        .ok_or(StrokeImportError::MissingSource)?;
    StrokeSource::open(file.path(), file.bytes())?.acquire()
}

#[cfg(test)]
mod tests;
