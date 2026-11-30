use std::collections::BTreeSet;

use thiserror::Error;
use zipeek_db::native::Connection;

use crate::inputs::VerifiedInputs;

mod domain;
mod queries;
mod repository;

pub use domain::{SourceFile, SourceIndex};
use domain::{HanziCharacter, StrokeRecord};
use repository::StrokeRepository;

#[derive(Debug, Error)]
pub enum StrokeImportError {
    #[error("Missing verified Hanzi Writer input")]
    MissingSource,
    #[error("Invalid Hanzi Writer data: {0}")]
    Invalid(String),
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
    let identity: SourceIndex = serde_json::from_slice(source.file().bytes())?;
    identity.validate()?;

    let mut seen = BTreeSet::new();
    let mut references = Vec::new();
    for file in source.members() {
        let character = HanziCharacter::from_path(file.path())?;
        if !seen.insert(character) {
            return Err(StrokeImportError::Invalid(format!(
                "Duplicate character {}",
                character.as_char()
            )));
        }
        references.push(StrokeRecord::parse(character, file.bytes())?);
    }

    if references.is_empty() {
        return Err(StrokeImportError::Invalid(
            "No verified character files".to_owned(),
        ));
    }
    references.sort_by_key(|record| record.character);

    let digest = crate::sha256_hex(source.file().bytes());
    StrokeRepository::new(connection).insert(
        &identity.source_id(),
        &identity.revision,
        &digest,
        &identity.provenance_url(),
        &references,
    )?;
    Ok(references.len())
}

#[cfg(test)]
mod tests;
