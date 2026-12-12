use serde_json::Error as SerdeJsonError;
use std::str::Utf8Error;
use thiserror::Error;
use zipeek_core::hanzi_composition::Decomposition;

mod corpus;
mod layout;
mod source;

pub use corpus::{Corpus, Record, Token};
use layout::build_layout;
pub use source::{
    DATA_FILE, DecompositionSourceIndex, LICENSE_FILE, README_FILE, REPOSITORY, SOURCE_NAME,
};

#[derive(Debug, Error)]
pub enum DecompositionSourceError {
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
    Utf8(#[from] Utf8Error),
    #[error(transparent)]
    Json(#[from] SerdeJsonError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CorpusSummary {
    pub records: usize,
    pub component_edges: usize,
    pub missing_intermediate_edges: usize,
    pub playable_characters: usize,
}

pub struct Projection {
    pub corpus: Corpus,
    pub layouts: Vec<Decomposition>,
    pub summary: CorpusSummary,
}

impl Projection {
    pub fn parse(bytes: &[u8]) -> Result<Self, DecompositionSourceError> {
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
            return Err(DecompositionSourceError::InvalidSource(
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

pub fn validate_corpus(bytes: &[u8]) -> Result<CorpusSummary, DecompositionSourceError> {
    Ok(Projection::parse(bytes)?.summary)
}
