use std::{
    env::temp_dir,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};

use thiserror::Error;
use zipeek_db::native::Connection;

#[cfg(test)]
use zipeek_db::native::Parameters;
#[cfg(test)]
use crate::sha256_hex;
#[cfg(test)]
use refinement::refine_translation;

use crate::inputs::VerifiedInputs;

mod parse;
mod queries;
mod repository;
mod refinement;

#[cfg(test)]
mod tests;

use parse::parse_rows;
use repository::ProverbRepository;

const INPUT_NAME: &str = "chinese-proverbs";
const SCARBOROUGH_ID: &str = "scarborough-proverbs-1875";
const WIKISOURCE_ID: &str = "zengguang-xianwen-2680361-chatgpt";
const SCARBOROUGH_TITLE: &str = "A Collection of Chinese Proverbs (William Scarborough, 1875)";
const WIKISOURCE_TITLE: &str = "增廣昔時賢文";

#[derive(Debug, Error)]
pub enum ProverbImportError {
    #[error("required verified source chinese-proverbs is missing")]
    MissingSource,
    #[error("proverb input staging failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("proverb database operation failed: {0}")]
    Database(#[from] zipeek_db::native::Error),
    #[error("invalid proverb CSV row {row}: {reason}")]
    InvalidRow { row: usize, reason: String },
    #[error("proverb import contained no usable rows")]
    EmptyInput,
    #[error("cannot assign a BIGINT proverb identifier")]
    IdOverflow,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ProverbImportSummary {
    pub source_rows: usize,
    pub imported: usize,
    pub empty_rows: usize,
    pub duplicates: usize,
    pub refined_translations: usize,
}

struct StagedCsv(PathBuf);

impl StagedCsv {
    fn new(bytes: &[u8]) -> Result<Self, std::io::Error> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        let path = temp_dir().join(format!("zipeek-proverbs-{}-{nonce}.csv", id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let staged = Self(path);
        let written = file.write_all(bytes);
        drop(file);
        written?;
        Ok(staged)
    }
}

impl Drop for StagedCsv {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.0) {
            tracing::warn!(%error, "Could not remove staged proverb CSV");
        }
    }
}

pub fn import_proverbs(
    connection: &Connection,
    inputs: &VerifiedInputs,
) -> Result<ProverbImportSummary, ProverbImportError> {
    let source = inputs
        .source(INPUT_NAME)
        .ok_or(ProverbImportError::MissingSource)?;
    import_bytes(connection, source.file().bytes())
}

fn import_bytes(
    connection: &Connection,
    bytes: &[u8],
) -> Result<ProverbImportSummary, ProverbImportError> {
    let staged = StagedCsv::new(bytes)?;
    let path = staged.0.to_string_lossy().replace('\\', "/").replace('\'', "''");
    let (entries, mut summary) = parse_rows(connection, &path)?;
    if entries.is_empty() {
        return Err(ProverbImportError::EmptyInput);
    }

    summary.imported = ProverbRepository::new(connection)
        .insert(entries, &crate::sha256_hex(bytes))?;
    Ok(summary)
}
