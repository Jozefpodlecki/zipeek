use std::time::Duration;
use std::{
    error::Error as StdError,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use tauri::{App, AppHandle, Manager, RunEvent, path::BaseDirectory};
use tauri_plugin_fs::FsExt;
use zipeek_native::database::*;

struct DictionaryAssets {
    path: PathBuf,
    prepared: Mutex<bool>,
}

#[derive(Deserialize)]
struct DictionaryManifest {
    size_bytes: u64,
    sha256: String,
}

impl DictionaryManifest {
    fn validate(&self) -> io::Result<()> {
        if self.size_bytes == 0
            || self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        {
            return Err(io::Error::other("Invalid packaged dictionary manifest"));
        }
        Ok(())
    }

    fn verify(&self, input: impl Read, mut output: impl Write) -> io::Result<()> {
        let mut input = input.take(self.size_bytes.saturating_add(1));
        let mut digest = Sha256::new();
        let mut count = 0u64;
        let mut buffer = [0u8; 65536];
        loop {
            let read = input.read(&mut buffer)?;
            if read == 0 {
                break;
            }
            count += read as u64;
            if count > self.size_bytes {
                return Err(io::Error::other(
                    "Packaged dictionary exceeds its declared size",
                ));
            }
            digest.update(&buffer[..read]);
            output.write_all(&buffer[..read])?;
        }

        let checksum: String = digest
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();

        if count != self.size_bytes || checksum != self.sha256 {
            return Err(io::Error::other(
                "Packaged dictionary size or checksum mismatch",
            ));
        }
        Ok(())
    }
}

pub(super) fn setup(app: &mut App, data_root: PathBuf) -> Result<(), Box<dyn StdError>> {
    let dictionary = data_root.join("dictionary/hanzi.duckdb");
    let resource_store = ResourceSettingsStore::open(&data_root).map_err(io::Error::other)?;
    let resources = resource_store.status().map_err(io::Error::other)?.startup;
    app.manage(resource_store);
    app.manage(NativeDatabase::new(DatabasePaths {
        dictionary: DictionarySource::AppPrivate(dictionary.clone()),
        personal: Some(data_root.join("zipeek-personal.duckdb")),
        fts: FtsProvider::BuiltIn,
        access: DictionaryAccess::ReadOnly,
        resources,
        diagnostics_directory: data_root.join("logs").join("duckdb"),
        temporary_directory: Some(app.path().app_cache_dir()?.join("duckdb")),
    })?);
    app.manage(DictionaryAssets {
        path: dictionary,
        prepared: Mutex::new(false),
    });
    Ok(())
}

pub(super) async fn prepare_dictionary(app: AppHandle) -> Result<(), DatabaseError> {
    tauri::async_runtime::spawn_blocking(move || prepare(&app))
        .await
        .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
        .map_err(|error| DatabaseError::Operation(format!("Prepare Android dictionary: {error}")))
}

fn asset(app: &AppHandle, name: &str) -> io::Result<File> {
    let path = app
        .path()
        .resolve(name, BaseDirectory::Resource)
        .map_err(io::Error::other)?;
    let mut options = tauri_plugin_fs::OpenOptions::new();
    options.read(true);
    app.fs().open(path, options).map_err(io::Error::other)
}

fn regular_file(path: &Path) -> io::Result<Option<fs::Metadata>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_file() => Ok(Some(metadata)),
        Ok(_) => Err(io::Error::other(format!(
            "Expected a regular file: {}",
            path.display()
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn prepare(app: &AppHandle) -> io::Result<()> {
    let assets = app.state::<DictionaryAssets>();
    let mut prepared = assets
        .prepared
        .lock()
        .map_err(|_| io::Error::other("Dictionary preparation lock unavailable"))?;
    if *prepared {
        return Ok(());
    }
    let manifest: DictionaryManifest =
        serde_json::from_reader(asset(app, "dictionary/manifest.json")?.take(4096))?;
    manifest.validate()?;
    let path = &assets.path;
    let directory = path
        .parent()
        .ok_or_else(|| io::Error::other("Missing dictionary directory"))?;
    fs::create_dir_all(directory)?;
    let lock_path = directory.join("prepare.lock");
    regular_file(&lock_path)?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(lock_path)?;
    lock.try_lock().map_err(io::Error::other)?;
    if regular_file(&path.with_file_name("hanzi.duckdb.wal"))?.is_some() {
        return Err(io::Error::other(
            "Unexpected Android dictionary WAL; refusing to replace dictionary",
        ));
    }
    if let Some(metadata) = regular_file(path)?
        && metadata.len() == manifest.size_bytes
        && manifest.verify(File::open(path)?, io::sink()).is_ok()
    {
        *prepared = true;
        return Ok(());
    }
    let staging = path.with_file_name("hanzi.duckdb.staging");
    if regular_file(&staging)?.is_some() {
        fs::remove_file(&staging)?;
    }
    let mut output = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&staging)?;
    let copied = (|| -> io::Result<()> {
        manifest.verify(asset(app, "dictionary/hanzi.duckdb")?, &mut output)?;
        output.sync_all()?;
        Ok(())
    })();
    drop(output);
    if let Err(error) = copied {
        if let Err(cleanup) = fs::remove_file(&staging) {
            tracing::warn!(%cleanup, "Cannot remove incomplete Android dictionary staging file");
        }
        return Err(error);
    }
    fs::rename(&staging, path)?;
    File::open(directory)?.sync_all()?;
    *prepared = true;
    tracing::info!(bytes = manifest.size_bytes, "Android dictionary prepared");
    Ok(())
}

pub(super) fn handle_event(app: &AppHandle, event: RunEvent) {
    if matches!(event, RunEvent::Exit) {
        let database = app.state::<NativeDatabase>().inner().clone();
        match tauri::async_runtime::block_on(async {
            tokio::time::timeout(Duration::from_secs(2), database.close()).await
        }) {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!(%error, "Android database close failed"),
            Err(error) => tracing::warn!(%error, "Android database close timed out"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asset_verification_rejects_short_long_and_corrupt_inputs() {
        let bytes = b"dictionary";
        let manifest = DictionaryManifest {
            size_bytes: bytes.len() as u64,
            sha256: format!("{:x}", Sha256::digest(bytes)),
        };
        manifest.validate().unwrap();
        let mut output = Vec::new();
        manifest.verify(bytes.as_slice(), &mut output).unwrap();
        assert_eq!(output, bytes);
        for invalid in [b"dict".as_slice(), b"dictionaryX", b"dictionarx"] {
            assert!(manifest.verify(invalid, io::sink()).is_err());
        }
    }
}
