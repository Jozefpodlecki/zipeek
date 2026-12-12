use crate::inputs;
use crate::inputs::InputError;
use io::Error as IoError;
use serde_json::Error as SerdeJsonError;
use std::{
    io,
    path::{Path, PathBuf},
};
use thiserror::Error;

mod domain;
mod source;

pub use crate::git_objects::GitObjectError;
pub use domain::{
    HANZI_WRITER_REPOSITORY, HanziCharacter, SourceFile, SourceIndex, StrokeMedian, StrokePath,
    StrokeRecord, StrokeReference,
};
pub use source::StrokeSource;

#[derive(Debug, Error)]
pub enum StrokeSourceError {
    #[error("Missing verified Hanzi Writer input")]
    MissingSource,
    #[error("Invalid Hanzi Writer data: {0}")]
    Invalid(String),
    #[error("Could not read Hanzi Writer notice {path}: {source}")]
    NoticeRead { path: PathBuf, source: IoError },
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
    Input(#[from] InputError),
    #[error(transparent)]
    Json(#[from] SerdeJsonError),
}

pub fn prepare_source(manifest: &Path) -> Result<usize, StrokeSourceError> {
    let file = inputs::verify_source_index(manifest, "hanzi-writer")?
        .ok_or(StrokeSourceError::MissingSource)?;
    StrokeSource::open(file.path(), file.bytes())?.acquire()
}

#[cfg(test)]
mod tests;
