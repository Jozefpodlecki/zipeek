use std::collections::BTreeSet;
use thiserror::Error;
use zipeek_assets::{
    decompositions::{
        CorpusSummary, DecompositionSourceError, DecompositionSourceIndex, Projection, SOURCE_NAME,
    },
    inputs::VerifiedInputs,
};
use zipeek_core::hanzi_composition::{Decomposition, is_component_glyph};
use zipeek_data_protocol::LexicalEntry;
use zipeek_db::native::Connection;
use zipeek_db::native::{Error as NativeError, StatementError};

mod repository;
use repository::DecompositionRepository;

#[derive(Debug, Error)]
pub enum DecompositionImportError {
    #[error(transparent)]
    Source(#[from] DecompositionSourceError),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] NativeError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("Decomposition insertion failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<DecompositionImportError>,
        rollback: NativeError,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportSummary {
    pub corpus: CorpusSummary,
    pub simplified_dictionary_characters: usize,
    pub playable_dictionary_characters: usize,
    pub playable_dictionary_words: usize,
}

pub fn import_decompositions(
    connection: &Connection,
    inputs: &VerifiedInputs,
    words: &[LexicalEntry],
) -> Result<ImportSummary, DecompositionImportError> {
    let source = inputs
        .source(SOURCE_NAME)
        .ok_or(DecompositionSourceError::MissingSource)?;
    let index: DecompositionSourceIndex = serde_json::from_slice(source.file().bytes())?;
    let corpus_bytes = index.verified_corpus(inputs)?;
    let projection = Projection::parse(corpus_bytes)?;
    let playable: BTreeSet<_> = projection
        .layouts
        .iter()
        .map(Decomposition::character)
        .collect();
    let dictionary: BTreeSet<_> = words
        .iter()
        .flat_map(|word| word.simplified.chars())
        .filter(|glyph| is_component_glyph(*glyph))
        .collect();
    let summary = ImportSummary {
        corpus: projection.summary,
        simplified_dictionary_characters: dictionary.len(),
        playable_dictionary_characters: dictionary.intersection(&playable).count(),
        playable_dictionary_words: words
            .iter()
            .filter(|word| {
                word.senses
                    .iter()
                    .any(|sense| !sense.glosses.is_empty() || sense.definition.is_some())
                    && !word.pinyin.trim().is_empty()
                    && word
                        .simplified
                        .chars()
                        .any(|glyph| playable.contains(&glyph))
            })
            .count(),
    };
    DecompositionRepository::new(connection).insert(&index, &projection)?;
    Ok(summary)
}
