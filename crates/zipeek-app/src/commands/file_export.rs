use fs::File;
use std::{
    collections::VecDeque,
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
};
use zipeek_db::query_export::QueryExportError;
use zipeek_native::database::NativeDatabase;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use thiserror::Error;
use zipeek_db::query_export::{
    ExportFormat, ExportPath, ExportReceipt, ExportRequest, QueryFileRequest,
};

const MAX_RECEIPTS: usize = 128;

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum FileExportError {
    #[error("Export exceeds the 16 MiB limit")]
    TooLarge,
    #[error("Invalid export filename")]
    InvalidFilename,
    #[error("Downloads directory unavailable: {0}")]
    Directory(String),
    #[error("Could not write export: {0}")]
    Write(String),
    #[error("Could not allocate a unique export filename")]
    NameExhausted,
    #[error("Export receipt is no longer available")]
    UnknownReceipt,
    #[error("Could not open exported file location: {0}")]
    Reveal(String),
    #[error("Export worker failed: {0}")]
    Worker(String),
    #[error("Invalid dictionary export query: {0}")]
    Query(String),
    #[error("Export registry unavailable")]
    Registry,
}

#[derive(Default)]
pub struct ExportRegistry(Mutex<VecDeque<PathBuf>>);

fn reserve_unique(
    directory: &Path,
    stem: &str,
    format: ExportFormat,
) -> Result<(PathBuf, File), FileExportError> {
    for index in 0..10_000 {
        let suffix = if index == 0 {
            String::new()
        } else {
            format!("-{index}")
        };
        let path = directory.join(format!("{stem}{suffix}.{}", format.extension()));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(FileExportError::Write(error.to_string())),
        }
    }
    Err(FileExportError::NameExhausted)
}

fn write_unique(directory: &Path, request: &ExportRequest) -> Result<PathBuf, FileExportError> {
    request.validate().map_err(|error| match error {
        QueryExportError::InvalidFilename => FileExportError::InvalidFilename,
        _ => FileExportError::TooLarge,
    })?;
    let (path, mut file) = reserve_unique(directory, &request.filename_stem, request.format)?;
    if let Err(error) = file
        .write_all(request.contents.as_bytes())
        .and_then(|_| file.sync_all())
    {
        drop(file);
        let _ = fs::remove_file(&path);
        return Err(FileExportError::Write(error.to_string()));
    }
    Ok(path)
}

fn register_receipt(
    registry: &ExportRegistry,
    path: PathBuf,
) -> Result<ExportReceipt, FileExportError> {
    let mut receipts = registry.0.lock().map_err(|_| FileExportError::Registry)?;
    let receipt = ExportReceipt {
        filename: path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default(),
        path: ExportPath::new(path.to_string_lossy().into_owned()),
    };
    if receipts.len() >= MAX_RECEIPTS {
        receipts.pop_front();
    }
    receipts.push_back(path);
    Ok(receipt)
}

#[tauri::command]
pub async fn export_file(
    app: AppHandle,
    request: ExportRequest,
) -> Result<ExportReceipt, FileExportError> {
    tauri::async_runtime::spawn_blocking(move || export_blocking(&app, request))
        .await
        .map_err(|error| FileExportError::Worker(error.to_string()))?
}

fn export_blocking(
    app: &AppHandle,
    request: ExportRequest,
) -> Result<ExportReceipt, FileExportError> {
    let registry = app.state::<ExportRegistry>();
    let directory = app
        .path()
        .download_dir()
        .map_err(|error| FileExportError::Directory(error.to_string()))?;
    fs::create_dir_all(&directory)
        .map_err(|error| FileExportError::Directory(error.to_string()))?;
    let path = write_unique(&directory, &request)?;
    register_receipt(&registry, path)
}

#[tauri::command]
pub async fn export_dictionary_query(
    app: AppHandle,
    request: QueryFileRequest,
) -> Result<ExportReceipt, FileExportError> {
    request
        .statement()
        .map_err(|error| FileExportError::Query(error.to_string()))?;
    let directory = app
        .path()
        .download_dir()
        .map_err(|error| FileExportError::Directory(error.to_string()))?;
    let stem = request.filename_stem.clone();
    let format = request.format;
    let (path, file) = tauri::async_runtime::spawn_blocking(move || {
        fs::create_dir_all(&directory)
            .map_err(|error| FileExportError::Directory(error.to_string()))?;
        reserve_unique(&directory, &stem, format)
    })
    .await
    .map_err(|error| FileExportError::Worker(error.to_string()))??;
    let database = app.state::<NativeDatabase>();
    if let Err(error) = database.export_query(request, file).await {
        let _ = fs::remove_file(&path);
        return Err(FileExportError::Query(error.to_string()));
    }
    register_receipt(&app.state::<ExportRegistry>(), path)
}

#[tauri::command]
pub fn reveal_export(
    registry: State<'_, ExportRegistry>,
    path: String,
) -> Result<(), FileExportError> {
    let requested = PathBuf::from(path);
    let receipts = registry.0.lock().map_err(|_| FileExportError::Registry)?;
    let path = receipts
        .iter()
        .find(|path| path.as_path() == requested.as_path())
        .ok_or(FileExportError::UnknownReceipt)?
        .clone();
    drop(receipts);
    if !path.is_file() {
        return Err(FileExportError::UnknownReceipt);
    }
    #[cfg(target_os = "windows")]
    let result = Command::new("explorer.exe")
        .arg("/select,")
        .arg(&path)
        .spawn();
    #[cfg(target_os = "macos")]
    let result = Command::new("open").arg("-R").arg(&path).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let result = Command::new("xdg-open")
        .arg(path.parent().ok_or(FileExportError::UnknownReceipt)?)
        .spawn();
    result
        .map(|_| ())
        .map_err(|error| FileExportError::Reveal(error.to_string()))
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;
    use zipeek_db::query_export::ExportSource;

    #[test]
    fn export_never_overwrites_an_existing_file() {
        let directory = env::temp_dir().join(format!(
            "zipeek-export-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let request = ExportRequest {
            source: ExportSource::TablePreview,
            filename_stem: "test".into(),
            format: ExportFormat::Json,
            contents: "[]".into(),
        };
        let first = write_unique(&directory, &request).unwrap();
        let second = write_unique(&directory, &request).unwrap();
        assert_ne!(first, second);
        assert_eq!(fs::read_to_string(first).unwrap(), "[]");
        fs::remove_dir_all(directory).unwrap();
    }
}
