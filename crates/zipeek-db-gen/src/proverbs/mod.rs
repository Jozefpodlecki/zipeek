use std::{
    collections::{BTreeMap, btree_map::Entry},
    env::temp_dir,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::Deserialize;
use thiserror::Error;
use zipeek_db::native::{Connection, DatabaseSession, Parameters, QueryParameter};

use crate::{
    bulk::{BULK_ROWS, bulk_sql},
    inputs::VerifiedInputs,
    sha256_hex,
};

mod refinement;

#[cfg(test)]
mod tests;

use refinement::{normalize_whitespace, refine_translation};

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

#[derive(Deserialize)]
struct SourceRow {
    traditional: Option<String>,
    english_translation: Option<String>,
    source_title: Option<String>,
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
        .sources()
        .iter()
        .find(|source| source.name() == INPUT_NAME)
        .ok_or(ProverbImportError::MissingSource)?;
    import_bytes(connection, source.file().bytes())
}

fn import_bytes(
    connection: &Connection,
    bytes: &[u8],
) -> Result<ProverbImportSummary, ProverbImportError> {
    let staged = StagedCsv::new(bytes)?;
    let path = staged
        .0
        .to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''");
    let query = format!(
        r#"SELECT to_json(struct_pack(traditional := traditional_chinese,
             english_translation := english_translation, source_title := source_title))::VARCHAR
           FROM read_csv('{path}', header = true, all_varchar = true, delim = ',',
             quote = '"', escape = '"', strict_mode = true, null_padding = false,
             ignore_errors = false, parallel = false)"#
    );
    let mut result = connection.query(&query, Parameters::None)?;
    let mut summary = ProverbImportSummary::default();
    let mut entries = BTreeMap::new();
    while let Some(chunk) = result.next_chunk()? {
        let reader = chunk.get_vector_at::<String>(0)?.reader()?;
        for value in reader.iter() {
            summary.source_rows += 1;
            let row = summary.source_rows + 1;
            let invalid = |reason: String| ProverbImportError::InvalidRow { row, reason };
            let source: SourceRow =
                serde_json::from_str(value.ok_or_else(|| invalid("missing CSV row".into()))?)
                    .map_err(|error| invalid(error.to_string()))?;
            let traditional =
                normalize_whitespace(source.traditional.as_deref().unwrap_or_default());
            let original = source.english_translation.unwrap_or_default();
            if traditional.is_empty() && original.trim().is_empty() {
                summary.empty_rows += 1;
                continue;
            }
            let english = refine_translation(&original);
            if traditional.is_empty() || english.is_empty() {
                return Err(invalid("both traditional Chinese and English translation must be nonempty after refinement".into()));
            }
            let source_id = match source.source_title.as_deref().map(str::trim) {
                Some(SCARBOROUGH_TITLE) => SCARBOROUGH_ID,
                Some(WIKISOURCE_TITLE) => WIKISOURCE_ID,
                other => return Err(invalid(format!("unknown source attribution: {other:?}"))),
            };
            if english != original {
                summary.refined_translations += 1;
            }
            if let Entry::Vacant(entry) = entries.entry((traditional, english)) {
                entry.insert(source_id);
            } else {
                summary.duplicates += 1;
            }
        }
    }
    drop(result);
    if entries.is_empty() {
        return Err(ProverbImportError::EmptyInput);
    }
    let mut transaction = DatabaseSession::new(connection).transaction()?;
    let digest = sha256_hex(bytes);
    for (source_id, title, version, license, uri) in [
        (
            SCARBOROUGH_ID,
            SCARBOROUGH_TITLE,
            "1875; supplied OCR/transcription",
            "Public-domain historical text; CC-BY-SA-4.0 dataset",
            "https://archive.org/details/cu31924023892981",
        ),
        (
            WIKISOURCE_ID,
            WIKISOURCE_TITLE,
            "Wikisource revision 2680361; supplied ChatGPT translations",
            "Public-domain Chinese text; CC-BY-SA-4.0 dataset",
            "https://zh.wikisource.org/w/index.php?title=增廣昔時賢文&oldid=2680361",
        ),
    ] {
        if entries.values().any(|value| *value == source_id) {
            connection.execute(
                "INSERT INTO data_sources (source_id, source_name, source_version, source_sha256, license_id, provenance_uri) VALUES ($1,$2,$3,$4,$5,$6)",
                Parameters::Positional(&[&source_id, &title, &version, &digest, &license, &uri]),
            )?;
        }
    }
    let rows: Vec<_> = entries
        .into_iter()
        .enumerate()
        .map(|(index, ((traditional, english), source))| {
            let id = i64::try_from(index + 1).map_err(|_| ProverbImportError::IdOverflow)?;
            Ok((id, traditional, english, source))
        })
        .collect::<Result<_, ProverbImportError>>()?;
    for chunk in rows.chunks(BULK_ROWS) {
        let sql = bulk_sql(
            "INSERT INTO proverbs (proverb_id, traditional, english_translation, source_id)",
            4,
            chunk.len(),
        );
        let statement = connection.prepare(&sql, true)?;
        let parameters: Vec<&dyn QueryParameter> = chunk
            .iter()
            .flat_map(|row| [&row.0 as &dyn QueryParameter, &row.1, &row.2, &row.3])
            .collect();
        statement
            .execute(Parameters::Positional(&parameters))?
            .drain()?;
    }
    transaction.commit()?;
    summary.imported = rows.len();
    Ok(summary)
}
