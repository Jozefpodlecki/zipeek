use std::process::id as process_id;
use std::io::Error as IoError;
use std::io::ErrorKind;
use std::{
    fs::{self, File, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

use serde::{Serialize, de::DeserializeOwned};

use crate::error::*;

const MAX_RECORD_BYTES: u64 = 16 * 1024 * 1024;

pub(crate) fn io_error(path: &Path, source: IoError) -> CompilerError {
    CompilerError::Io {
        path: path.to_path_buf(),
        source,
    }
}

pub(crate) fn json_error(path: &Path, source: serde_json::Error) -> CompilerError {
    CompilerError::Json {
        path: path.to_path_buf(),
        source,
    }
}

pub(crate) fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let file = File::open(path).map_err(|source| io_error(path, source))?;
    serde_json::from_reader(BufReader::new(file)).map_err(|source| json_error(path, source))
}

pub(crate) fn parse_records<T: DeserializeOwned>(
    path: &Path,
    mut reader: impl BufRead,
) -> Result<Vec<T>> {
    let mut buffer = Vec::new();
    let mut records = Vec::new();
    let mut line = 0;
    loop {
        buffer.clear();
        let bytes = reader
            .by_ref()
            .take(MAX_RECORD_BYTES + 1)
            .read_until(b'\n', &mut buffer)
            .map_err(|source| io_error(path, source))?;
        if bytes == 0 {
            break;
        }
        line += 1;
        if bytes as u64 > MAX_RECORD_BYTES {
            return Err(CompilerError::RecordTooLarge {
                path: path.to_path_buf(),
                line,
            });
        }
        let record = serde_json::from_slice(&buffer).map_err(|source| CompilerError::JsonLine {
            path: path.to_path_buf(),
            line,
            source,
        })?;
        records.push(record);
    }
    Ok(records)
}

pub(crate) fn read_records<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    let file = File::open(path).map_err(|source| io_error(path, source))?;
    parse_records(path, BufReader::new(file))
}

pub(crate) fn numbered_batches(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut batches = Vec::new();
    let paths = fs::read_dir(directory).map_err(|source| io_error(directory, source))?;
    for entry in paths {
        let entry = entry.map_err(|source| io_error(directory, source))?;
        let path = entry.path();
        if path.extension().and_then(|value| value.to_str()) != Some("jsonl") {
            continue;
        }
        let name = path.file_name().and_then(|value| value.to_str());
        let file_type = entry
            .file_type()
            .map_err(|source| io_error(&path, source))?;
        if !file_type.is_file() {
            return Err(CompilerError::BatchName { path });
        }
        if matches!(
            name,
            Some("omissions.jsonl" | "example_sentences.jsonl" | "entry_example_sentences.jsonl")
        ) {
            continue;
        }
        let number = name
            .and_then(|name| name.strip_suffix(".jsonl"))
            .and_then(|stem| stem.parse::<usize>().ok())
            .filter(|number| *number > 0);
        let Some(number) = number else {
            return Err(CompilerError::BatchName { path });
        };
        if name != Some(format!("{number:03}.jsonl").as_str()) {
            return Err(CompilerError::BatchName { path });
        }
        batches.push((number, path));
    }
    batches.sort_unstable_by_key(|(number, _)| *number);
    for (index, (number, _)) in batches.iter().enumerate() {
        if *number != index + 1 {
            return Err(CompilerError::BatchGap {
                expected: index + 1,
            });
        }
    }
    Ok(batches.into_iter().map(|(_, path)| path).collect())
}

pub(crate) fn write_new(
    path: &Path,
    write: impl FnOnce(&mut BufWriter<File>) -> Result<()>,
) -> Result<()> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|source| io_error(path, source))?;
    let mut writer = BufWriter::new(file);
    let result = write(&mut writer).and_then(|()| {
        writer.flush().map_err(|source| io_error(path, source))?;
        writer
            .get_ref()
            .sync_all()
            .map_err(|source| io_error(path, source))
    });
    drop(writer);
    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

pub(crate) fn replace_binary(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let (temporary, mut file) = loop {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(
            ".zipeek-compile-{}-{sequence}.tmp",
            process_id()
        ));
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)
        {
            Ok(file) => break (temporary, file),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(io_error(&temporary, error)),
        }
    };
    let result = file.write_all(bytes).and_then(|()| file.sync_all());
    drop(file);
    let result = result
        .map_err(|source| io_error(&temporary, source))
        .and_then(|()| fs::rename(&temporary, path).map_err(|source| io_error(path, source)));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

pub(crate) fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    write_new(path, |writer| {
        serde_json::to_writer_pretty(&mut *writer, value)
            .map_err(|source| json_error(path, source))?;
        writer
            .write_all(b"\n")
            .map_err(|source| io_error(path, source))
    })
}

pub(crate) fn write_records<T: Serialize>(path: &Path, records: &[T]) -> Result<()> {
    write_new(path, |writer| {
        for record in records {
            serde_json::to_writer(&mut *writer, record)
                .map_err(|source| json_error(path, source))?;
            writer
                .write_all(b"\n")
                .map_err(|source| io_error(path, source))?;
        }
        Ok(())
    })
}

pub fn publish_new(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT_TEMP: AtomicU64 = AtomicU64::new(0);
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let temporary = loop {
        let sequence = NEXT_TEMP.fetch_add(1, Ordering::Relaxed);
        let temporary = parent.join(format!(
            ".zipeek-refine-{}-{sequence}.tmp",
            process_id()
        ));
        match write_new(&temporary, |writer| {
            writer
                .write_all(bytes)
                .map_err(|error| io_error(&temporary, error))
        }) {
            Ok(()) => break temporary,
            Err(CompilerError::Io { source, .. }) if source.kind() == ErrorKind::AlreadyExists => {
                continue;
            }
            Err(error) => return Err(error),
        }
    };
    let result = fs::hard_link(&temporary, path).map_err(|error| io_error(path, error));
    if let Err(error) = fs::remove_file(&temporary) {
        tracing::warn!(path = ?temporary, %error, "Cannot remove immutable publication temporary file");
    }
    result
}
