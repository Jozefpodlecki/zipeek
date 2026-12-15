use std::io::Error as IoError;
use std::path::PathBuf;
use thiserror::Error;
use zipeek_data_protocol::CodecError;
use zipeek_data_protocol::difficulty::DifficultyError;
use zipeek_db::native::{Error as DbError, StatementError};

#[derive(Debug, Error)]
pub enum LexicalImportError {
    #[error("invalid lexical source: {0}")]
    Source(String),
    #[error("cannot read compiled dictionary {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: IoError,
    },
    #[error(transparent)]
    Codec(#[from] CodecError),
    #[error(transparent)]
    Difficulty(#[from] DifficultyError),
    #[error("compiled dictionary does not match verified {0} catalogue")]
    Catalogue(&'static str),
    #[error("lexical entry ID {0} exceeds the current application INTEGER domain")]
    EntryId(u32),
    #[error("lexical insert into {table} failed: {source}")]
    Insert {
        table: &'static str,
        #[source]
        source: DbError,
    },
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("integer exceeds supported database parameter range")]
    IntegerRange,
    #[error("lexical enum has no textual label")]
    InvalidLabel,
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("lexical import failed ({original}); rollback failed: {rollback}")]
    Rollback {
        original: Box<LexicalImportError>,
        rollback: DbError,
    },
}
