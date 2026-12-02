use std::io::{self, Write};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use thiserror::Error;

pub const MAX_QUERY_EXPORT_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_NATIVE_QUERY_EXPORT_BYTES: u64 = 1024 * 1024 * 1024;
const MAX_EXPORT_QUERY_BYTES: usize = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportFormat {
    Csv,
    Json,
}

impl ExportFormat {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Csv => "CSV",
            Self::Json => "JSON",
        }
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Csv => "csv",
            Self::Json => "json",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExportSource {
    TablePreview,
    QueryResults,
}

impl ExportSource {
    pub const fn stem(self) -> &'static str {
        match self {
            Self::TablePreview => "zipeek-table-preview",
            Self::QueryResults => "zipeek-dictionary-preview",
        }
    }

    pub fn filename(self, format: ExportFormat) -> String {
        format!("{}.{}", self.stem(), format.extension())
    }
}

#[derive(Debug, Error)]
pub enum QueryExportError {
    #[error("Invalid export filename")]
    InvalidFilename,
    #[error("Export exceeds the configured size limit")]
    TooLarge,
    #[error("Invalid export query: {0}")]
    InvalidQuery(&'static str),
    #[error("Could not write query export: {0}")]
    Io(#[from] io::Error),
    #[error("Could not serialize query results: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportRequest {
    pub source: ExportSource,
    pub filename_stem: String,
    pub format: ExportFormat,
    pub contents: String,
}

impl ExportRequest {
    pub fn from_rows(
        source: ExportSource,
        format: ExportFormat,
        rows: &[Map<String, Value>],
        columns: &[String],
    ) -> Result<Self, QueryExportError> {
        let mut writer = QueryExportWriter::new(
            Vec::new(),
            format,
            columns.to_vec(),
            MAX_QUERY_EXPORT_BYTES as u64,
        )?;
        for row in rows {
            writer.write_row(row)?;
        }
        let contents = String::from_utf8(writer.finish()?)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        let request = Self {
            source,
            filename_stem: source.stem().into(),
            format,
            contents,
        };
        request.validate()?;
        Ok(request)
    }

    pub fn with_filename_stem(mut self, name: String) -> Result<Self, QueryExportError> {
        self.filename_stem = name;
        self.validate()?;
        Ok(self)
    }

    pub fn filename(&self) -> String {
        format!("{}.{}", self.filename_stem, self.format.extension())
    }

    pub fn validate(&self) -> Result<(), QueryExportError> {
        validate_filename_stem(&self.filename_stem)?;
        if self.contents.len() > MAX_QUERY_EXPORT_BYTES {
            return Err(QueryExportError::TooLarge);
        }
        Ok(())
    }
}

fn validate_filename_stem(stem: &str) -> Result<(), QueryExportError> {
    if stem.is_empty()
        || stem.len() > 160
        || !stem
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return Err(QueryExportError::InvalidFilename);
    }
    Ok(())
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QueryFileRequest {
    pub source: ExportSource,
    pub filename_stem: String,
    pub format: ExportFormat,
    pub sql: String,
    pub columns: Vec<String>,
}

impl QueryFileRequest {
    pub fn new(
        source: ExportSource,
        format: ExportFormat,
        name: &str,
        timestamp: &str,
        sql: String,
        columns: Vec<String>,
    ) -> Result<Self, QueryExportError> {
        let stem: String = name
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() || matches!(character, '_' | '-') {
                    character
                } else {
                    '-'
                }
            })
            .take(120)
            .collect();
        let request = Self {
            source,
            format,
            filename_stem: format!("{stem}-{timestamp}"),
            sql,
            columns,
        };
        request.statement()?;
        Ok(request)
    }

    pub fn statement(&self) -> Result<&str, QueryExportError> {
        validate_filename_stem(&self.filename_stem)?;
        if self.columns.len() > 2048 || self.columns.iter().any(|column| column.len() > 2048) {
            return Err(QueryExportError::InvalidQuery("Invalid export columns"));
        }
        validated_select(&self.sql).map_err(QueryExportError::InvalidQuery)
    }
}

pub struct QueryExportWriter<W: Write> {
    writer: W,
    format: ExportFormat,
    columns: Vec<String>,
    rows: usize,
    written: u64,
    limit: u64,
}

impl<W: Write> QueryExportWriter<W> {
    pub fn new(
        writer: W,
        format: ExportFormat,
        columns: Vec<String>,
        limit: u64,
    ) -> Result<Self, QueryExportError> {
        let mut export = Self {
            writer,
            format,
            columns,
            rows: 0,
            written: 0,
            limit,
        };
        if format == ExportFormat::Json {
            export.append(b"[")?;
        } else if !export.columns.is_empty() {
            export.write_header()?;
        }
        Ok(export)
    }

    fn append(&mut self, bytes: &[u8]) -> Result<(), QueryExportError> {
        let next = self
            .written
            .checked_add(bytes.len() as u64)
            .ok_or(QueryExportError::TooLarge)?;
        if next > self.limit {
            return Err(QueryExportError::TooLarge);
        }
        self.writer.write_all(bytes)?;
        self.written = next;
        Ok(())
    }

    fn write_header(&mut self) -> Result<(), QueryExportError> {
        let line = self
            .columns
            .iter()
            .map(|column| csv_cell(column))
            .collect::<Vec<_>>()
            .join(",")
            + "\r\n";
        self.append(line.as_bytes())
    }

    pub fn write_row(&mut self, row: &Map<String, Value>) -> Result<(), QueryExportError> {
        match self.format {
            ExportFormat::Csv => {
                if self.columns.is_empty() && self.rows == 0 {
                    self.columns = row.keys().cloned().collect();
                    self.write_header()?;
                }
                let line = self
                    .columns
                    .iter()
                    .map(|column| csv_value(row.get(column)))
                    .collect::<Vec<_>>()
                    .join(",")
                    + "\r\n";
                self.append(line.as_bytes())?;
            }
            ExportFormat::Json => {
                if self.rows > 0 {
                    self.append(b",\n")?;
                }
                self.append(&serde_json::to_vec(row)?)?;
            }
        }
        self.rows += 1;
        Ok(())
    }

    pub fn finish(mut self) -> Result<W, QueryExportError> {
        if self.format == ExportFormat::Json {
            self.append(b"]\n")?;
        }
        self.writer.flush()?;
        Ok(self.writer)
    }
}

fn csv_value(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => csv_cell(text),
        Some(Value::Null) | None => csv_cell(""),
        Some(Value::Number(number)) => number.to_string(),
        Some(value) => csv_cell(&value.to_string()),
    }
}

pub fn validated_select(sql: &str) -> Result<&str, &'static str> {
    let trimmed = sql.trim();
    if trimmed.is_empty() || trimmed.len() > MAX_EXPORT_QUERY_BYTES {
        return Err("Enter a SELECT query of at most 2048 bytes");
    }
    let statement = trimmed.strip_suffix(';').unwrap_or(trimmed).trim_end();
    let normalized = statement.to_ascii_lowercase();
    if !normalized.starts_with("select ") && !normalized.starts_with("select\n") {
        return Err("Only SELECT statements are supported");
    }
    if normalized.contains(';') || normalized.contains("--") || normalized.contains("/*") {
        return Err("Multiple statements and SQL comments are not supported");
    }
    for token in [
        "read_csv",
        "read_json",
        "read_parquet",
        "read_text(",
        "read_blob(",
        "parquet_scan",
        "delta_scan",
        "iceberg_scan",
        "glob(",
        "httpfs",
        "duckdb_extensions",
        "attach",
        "install",
        "load ",
        "copy ",
        "export ",
        "pragma ",
        " from read_",
        "sqlite_scan",
        "postgres_scan",
        "mysql_scan",
        "query_table",
        "getenv(",
        "current_setting(",
        "secret",
    ] {
        if normalized.contains(token) {
            return Err("External I/O and administrative SQL are unavailable here");
        }
    }
    Ok(statement)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(transparent)]
pub struct ExportPath(String);

impl ExportPath {
    pub fn new(path: String) -> Self {
        Self(path)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ExportReceipt {
    pub filename: String,
    pub path: ExportPath,
}

pub fn as_csv_with_columns(rows: &[Map<String, Value>], columns: &[String]) -> String {
    let mut csv = columns
        .iter()
        .map(|column| csv_cell(column))
        .collect::<Vec<_>>()
        .join(",");
    csv.push_str("\r\n");
    for row in rows {
        csv.push_str(
            &columns
                .iter()
                .map(|column| csv_value(row.get(column)))
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push_str("\r\n");
    }
    csv
}

fn csv_cell(text: &str) -> String {
    let safe = if text
        .chars()
        .next()
        .is_some_and(|first| matches!(first, '=' | '+' | '-' | '@' | '\t' | '\r'))
    {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn csv_preserves_columns_quotes_unicode_and_neutralizes_formulas() {
        let row = Map::from_iter([
            ("text".into(), Value::String("汉字,\"quoted\"\nnext".into())),
            ("formula".into(), Value::String("=1+1".into())),
            ("number".into(), Value::from(-5)),
        ]);
        let columns = ["text", "missing", "formula", "number"].map(String::from);
        let request = ExportRequest::from_rows(
            ExportSource::QueryResults,
            ExportFormat::Csv,
            &[row],
            &columns,
        )
        .unwrap();
        assert_eq!(
            request.contents,
            "\"text\",\"missing\",\"formula\",\"number\"\r\n\"汉字,\"\"quoted\"\"\nnext\",\"\",\"'=1+1\",-5\r\n"
        );
    }

    #[test]
    fn streaming_limit_includes_json_delimiters_and_empty_csv_header() {
        let mut writer = QueryExportWriter::new(Vec::new(), ExportFormat::Json, vec![], 3).unwrap();
        writer.write_row(&Map::new()).unwrap();
        assert!(matches!(writer.finish(), Err(QueryExportError::TooLarge)));
        let writer =
            QueryExportWriter::new(Vec::new(), ExportFormat::Csv, vec!["word".into()], 8).unwrap();
        assert_eq!(writer.finish().unwrap(), b"\"word\"\r\n");
        assert!(matches!(
            QueryExportWriter::new(Vec::new(), ExportFormat::Csv, vec!["word".into()], 7),
            Err(QueryExportError::TooLarge)
        ));
    }

    #[test]
    fn rejects_unsafe_filenames_and_external_queries() {
        for stem in ["", "../outside", "C:\\outside", "name.csv", "a/b"] {
            assert!(matches!(
                validate_filename_stem(stem),
                Err(QueryExportError::InvalidFilename)
            ));
        }
        for sql in [
            "DELETE FROM lexical_entries",
            "SELECT 1; SELECT 2",
            "SELECT * FROM read_csv('private.csv')",
            "SELECT 1 -- comment",
        ] {
            assert!(validated_select(sql).is_err(), "{sql}");
        }
        assert_eq!(validated_select(" SELECT 1; ").unwrap(), "SELECT 1");
    }

    #[test]
    fn json_preserves_types_and_nulls() {
        let row = Map::from_iter([
            ("name".into(), Value::String("中文".into())),
            ("count".into(), Value::from(5)),
            ("available".into(), Value::Bool(true)),
            ("missing".into(), Value::Null),
        ]);
        let request = ExportRequest::from_rows(
            ExportSource::QueryResults,
            ExportFormat::Json,
            &[row.clone()],
            &[],
        )
        .unwrap();
        assert_eq!(
            serde_json::from_str::<Vec<Map<String, Value>>>(&request.contents).unwrap(),
            vec![row]
        );
    }

    #[test]
    fn rejects_oversized_utf8_payload() {
        let request = ExportRequest {
            source: ExportSource::TablePreview,
            filename_stem: "test".into(),
            format: ExportFormat::Csv,
            contents: "x".repeat(MAX_QUERY_EXPORT_BYTES + 1),
        };
        assert!(matches!(
            request.validate(),
            Err(QueryExportError::TooLarge)
        ));
    }
}
