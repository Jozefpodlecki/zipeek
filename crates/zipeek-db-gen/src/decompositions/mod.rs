use std::collections::BTreeSet;

use thiserror::Error;
use zipeek_core::hanzi_composition::{Decomposition, is_component_glyph};
use zipeek_data_protocol::LexicalEntry;
use zipeek_db::native::Connection;

use crate::inputs::VerifiedInputs;

mod corpus;
mod layout;
mod repository;
mod source;

use corpus::{Corpus, Token};
use layout::build_layout;
use repository::DecompositionRepository;
pub use source::{
    DATA_FILE, DecompositionSourceIndex, LICENSE_FILE, README_FILE, REPOSITORY, SOURCE_NAME,
};

#[derive(Debug, Error)]
pub enum DecompositionImportError {
    #[error(
        "Missing verified CJK Decomposition input; run cargo make prepare-decompositions before generating the dictionary"
    )]
    MissingSource,
    #[error("Invalid CJK Decomposition source: {0}")]
    InvalidSource(String),
    #[error("Invalid CJK Decomposition record at line {line}: {value}")]
    InvalidRecord { line: usize, value: String },
    #[error("Duplicate CJK Decomposition token {token} at line {line}")]
    DuplicateToken { token: String, line: usize },
    #[error(transparent)]
    Utf8(#[from] std::str::Utf8Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Database(#[from] zipeek_db::native::Error),
    #[error("Decomposition insertion failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<DecompositionImportError>,
        rollback: zipeek_db::native::Error,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CorpusSummary {
    pub records: usize,
    pub component_edges: usize,
    pub missing_intermediate_edges: usize,
    pub playable_characters: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportSummary {
    pub corpus: CorpusSummary,
    pub simplified_dictionary_characters: usize,
    pub playable_dictionary_characters: usize,
    pub playable_dictionary_words: usize,
}

struct Projection {
    corpus: Corpus,
    layouts: Vec<Decomposition>,
    summary: CorpusSummary,
}

impl Projection {
    fn parse(bytes: &[u8]) -> Result<Self, DecompositionImportError> {
        let corpus = Corpus::parse(bytes)?;
        let layouts: Vec<_> = corpus
            .records
            .keys()
            .filter_map(|token| {
                let Token::Glyph(glyph) = token else {
                    return None;
                };
                build_layout(&corpus, *glyph)
            })
            .collect();
        if layouts.is_empty() {
            return Err(DecompositionImportError::InvalidSource(
                "Corpus has no supported Build Hanzi layouts".into(),
            ));
        }
        let summary = CorpusSummary {
            records: corpus.records.len(),
            component_edges: corpus
                .records
                .values()
                .map(|record| record.components.len())
                .sum(),
            missing_intermediate_edges: corpus.missing_intermediates(),
            playable_characters: layouts.len(),
        };
        Ok(Self {
            corpus,
            layouts,
            summary,
        })
    }
}

pub fn validate_corpus(bytes: &[u8]) -> Result<CorpusSummary, DecompositionImportError> {
    Ok(Projection::parse(bytes)?.summary)
}

pub fn import_decompositions(
    connection: &Connection,
    inputs: &VerifiedInputs,
    words: &[LexicalEntry],
) -> Result<ImportSummary, DecompositionImportError> {
    let source = inputs
        .source(SOURCE_NAME)
        .ok_or(DecompositionImportError::MissingSource)?;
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
