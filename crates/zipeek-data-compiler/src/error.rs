use std::{io, path::PathBuf};

use thiserror::Error;
use zipeek_data_protocol::{CodecError, IdentityError, ValidationError};

#[derive(Debug, Error)]
pub(crate) enum CompilerError {
    #[error("{path:?}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{path:?}: {source}")]
    Json {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path:?}, line {line}: {source}")]
    JsonLine {
        path: PathBuf,
        line: usize,
        #[source]
        source: serde_json::Error,
    },
    #[error("{path:?}, line {line}: JSONL record exceeds the byte limit")]
    RecordTooLarge { path: PathBuf, line: usize },
    #[error("{path:?}: {source}")]
    Csv {
        path: PathBuf,
        #[source]
        source: csv::Error,
    },
    #[error("{path:?}: invalid data: {reason}")]
    Input { path: PathBuf, reason: String },
    #[error("{path:?}: invalid numbered JSONL batch name")]
    BatchName { path: PathBuf },
    #[error("missing numbered batch {expected:03}.jsonl")]
    BatchGap { expected: usize },
    #[error("{path:?}: expected at least one lexical entry")]
    EmptyBatch { path: PathBuf },
    #[error("{path:?}: lexical batch exceeds {limit} entries")]
    BatchTooLarge { path: PathBuf, limit: usize },
    #[error("{path:?}: expected {expected} source records, found {actual}")]
    RecordCount {
        path: PathBuf,
        expected: u32,
        actual: u32,
    },
    #[error("metadata does not match the required five-source inventory")]
    SourceInventory,
    #[error("{path:?}: catalogue does not match the pinned editorial metadata")]
    CatalogueMismatch { path: PathBuf },
    #[error(
        "metadata.json must not contain entries, omissions, sentences or associations; use the JSONL files"
    )]
    MetadataContainsRecords,
    #[error("cannot compile an empty dictionary")]
    EmptyDictionary,
    #[error(
        "publication blocked: unreviewed or unaccounted source records or unresolved source licensing; see audit"
    )]
    PublicationBlocked,
    #[error("entry {0} not found")]
    EntryNotFound(u32),
    #[error("{0}")]
    Usage(String),
    #[error(transparent)]
    Identity(#[from] IdentityError),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Codec(#[from] CodecError),
}

pub(crate) type Result<T> = std::result::Result<T, CompilerError>;
