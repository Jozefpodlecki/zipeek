use async_zip::error::ZipError;
use std::io::Error as IoError;
use std::str::Utf8Error;
use thiserror::Error;
use zipeek_db::native::{Error as NativeError, StatementError};

mod archive;
mod parse;
mod queries;
mod repository;
mod writer;

#[cfg(test)]
mod tests;

pub use writer::import_unicode;

const RADICAL_SOURCE: &str = "unicode-cjk-radicals";
const UNIHAN_ARCHIVE_SOURCE: &str = "unicode-unihan-archive";
const UNIHAN_MEMBER_NAME: &str = "Unihan_IRGSources.txt";
const UNIHAN_MEMBER_SIZE: u64 = 13_352_717;
const UNIHAN_MEMBER_SHA256: &str =
    "d1c817dd7db84295dab0643c277d97c2fa742c245f8824e6736c2a0935095325";
const RADICAL_ID: &str = "unicode-cjk-radicals-17.0.0";
const UNIHAN_ID: &str = "unicode-unihan-17.0.0";

#[derive(Debug, Error)]
pub enum UnicodeImportError {
    #[error("verified Unicode source {0} is missing")]
    MissingSource(&'static str),
    #[error("Unicode source {source_name} line {line}: {reason}")]
    InvalidLine {
        source_name: &'static str,
        line: usize,
        reason: String,
    },
    #[error("Unicode source {0} is not valid UTF-8: {1}")]
    Utf8(&'static str, #[source] Utf8Error),
    #[error("invalid Unihan ZIP archive: {0}")]
    Archive(#[from] ZipError),
    #[error("Unihan ZIP archive does not contain {0}")]
    ArchiveMemberMissing(&'static str),
    #[error(
        "Unihan ZIP member {name} has incorrect CRC32: expected {expected:08x}, found {actual:08x}"
    )]
    ArchiveMemberCrc {
        name: &'static str,
        expected: u32,
        actual: u32,
    },
    #[error("cannot read Unihan archive member: {0}")]
    ArchiveRead(#[from] IoError),
    #[error("Unihan archive member {name} has incorrect size: expected {expected}, found {actual}")]
    ArchiveMemberSize {
        name: &'static str,
        expected: u64,
        actual: u64,
    },
    #[error("Unihan archive member {name} has incorrect SHA-256: {actual}")]
    ArchiveMemberChecksum { name: &'static str, actual: String },
    #[error("Unicode database insertion failed: {0}")]
    Database(#[from] NativeError),
    #[error(transparent)]
    Statement(#[from] StatementError),
    #[error("Unicode insertion failed ({original}); rollback also failed: {rollback}")]
    Rollback {
        original: Box<UnicodeImportError>,
        rollback: NativeError,
    },
}

struct RadicalForm {
    number: i32,
    key: String,
    symbol: Option<String>,
    ideograph: String,
}

struct CharacterRadical {
    character: String,
    number: i32,
    key: String,
    residual: i32,
    kind: &'static str,
}

struct CharacterStrokes {
    character: String,
    strokes: i32,
}
