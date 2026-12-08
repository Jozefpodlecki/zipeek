use std::{fs, path::Path};

use serde::{Serialize, de::DeserializeOwned};

use crate::{
    error::{CompilerError, Result},
    jsonl::{io_error, publish_new},
};

use super::ClassifierError;

fn csv_error(path: &Path, source: csv::Error) -> CompilerError {
    CompilerError::Csv {
        path: path.into(),
        source,
    }
}

pub fn read<T: DeserializeOwned>(path: &Path, headers: &[&str], bytes: &[u8]) -> Result<Vec<T>> {
    let mut reader = csv::Reader::from_reader(bytes);
    let actual = reader.headers().map_err(|source| csv_error(path, source))?;
    if !actual.iter().eq(headers.iter().copied()) {
        return Err(ClassifierError::Headers { path: path.into() }.into());
    }
    reader
        .deserialize()
        .map(|row| row.map_err(|source| csv_error(path, source)))
        .collect()
}

pub fn read_file<T: DeserializeOwned>(path: &Path, headers: &[&str]) -> Result<Vec<T>> {
    let bytes = fs::read(path).map_err(|source| io_error(path, source))?;
    read(path, headers, &bytes)
}

pub fn write<T: Serialize>(path: &Path, headers: &[&str], rows: &[T]) -> Result<()> {
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(Vec::new());
    writer
        .write_record(headers)
        .map_err(|source| csv_error(path, source))?;
    for row in rows {
        writer
            .serialize(row)
            .map_err(|source| csv_error(path, source))?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|error| io_error(path, error.into_error()))?;
    publish_new(path, &bytes)
}
