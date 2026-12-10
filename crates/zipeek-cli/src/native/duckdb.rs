use std::{
    collections::BTreeMap,
    env::{consts::{ARCH, OS}, var_os},
    fs, io::{self, Read},
    path::{Path, PathBuf},
    process,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
#[cfg(any(windows, target_os = "linux"))]
use std::{
    env::{join_paths, split_paths},
    path::absolute,
    process::Command,
};

use flate2::read::GzDecoder;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use tar::Archive;
use tokio::{fs::File as AsyncFile, io::AsyncWriteExt};
use zipeek_assets::policy::ENGINE_VERSION;

use crate::{error::Result, integrity::hash_file};

#[derive(Deserialize, Serialize)]
struct PreparedNativeDuckdb {
    source: String,
    sha256: BTreeMap<String, String>,
}

pub fn directory(root: &Path) -> PathBuf {
    if let Some(directory) = var_os("DUCKDB_LIB_DIR").filter(|value| !value.is_empty()) {
        return root.join(directory);
    }

    // Resolve the native platform even when invoked outside cargo-make.
    let triple = match (OS, ARCH) {
        ("windows", "x86_64") if cfg!(target_env = "msvc") => "x86_64-pc-windows-msvc".to_owned(),
        ("windows", "aarch64") if cfg!(target_env = "msvc") => "aarch64-pc-windows-msvc".to_owned(),
        ("windows", "x86_64") if cfg!(target_env = "gnu") => "x86_64-pc-windows-gnu".to_owned(),
        ("linux", "x86_64") if cfg!(target_env = "gnu") => "x86_64-unknown-linux-gnu".to_owned(),
        ("linux", "aarch64") if cfg!(target_env = "gnu") => "aarch64-unknown-linux-gnu".to_owned(),
        _ => format!("{ARCH}-{OS}"),
    };
    root.join("target/native").join(triple).join("duckdb")
}

struct NativePlatform {
    release: &'static str,
    extension: &'static str,
    files: &'static [&'static str],
    runtime_library: &'static str,
}

impl NativePlatform {
    fn current() -> Option<Self> {
        let (release, extension) = match (OS, ARCH) {
            ("windows", "x86_64") => ("windows-amd64", "windows_amd64"),
            ("windows", "aarch64") => ("windows-arm64", "windows_arm64"),
            ("linux", "x86_64") if cfg!(target_env = "gnu") => {
                ("linux-amd64", "linux_amd64")
            }
            ("linux", "aarch64") if cfg!(target_env = "gnu") => {
                ("linux-arm64", "linux_arm64")
            }
            _ => return None,
        };
        let (files, runtime_library): (&[&str], &str) = if OS == "windows" {
            (&["duckdb.dll", "duckdb.lib", "duckdb.h"], "duckdb.dll")
        } else {
            (&["libduckdb.so", "duckdb.h"], "libduckdb.so")
        };
        Some(Self {
            release,
            extension,
            files,
            runtime_library,
        })
    }

    fn fts_source(&self, version: &str) -> String {
        let platform = self.extension;
        format!("https://extensions.duckdb.org/{version}/{platform}/fts.duckdb_extension.gz")
    }
}

pub fn runtime_library() -> Option<&'static str> {
    NativePlatform::current().map(|platform| platform.runtime_library)
}

#[cfg(any(windows, target_os = "linux"))]
pub fn configure_runtime(command: &mut Command, root: &Path) -> io::Result<()> {
    let platform = NativePlatform::current().ok_or_else(|| {
        io::Error::new(io::ErrorKind::Unsupported, "Unsupported native DuckDB platform")
    })?;
    let directory = absolute(directory(root))?;
    if !platform.files.iter().all(|name| directory.join(name).is_file()) {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "Native DuckDB is missing in {}; run cargo make prepare-native-duckdb",
                directory.display(),
            ),
        ));
    }
    let variable = if cfg!(windows) {
        "PATH"
    } else {
        "LD_LIBRARY_PATH"
    };
    let existing = var_os(variable).unwrap_or_default();
    let paths = Some(directory)
        .into_iter()
        .chain(split_paths(&existing).filter(|path| !path.as_os_str().is_empty()));
    command.env(variable, join_paths(paths).map_err(io::Error::other)?);
    Ok(())
}

pub async fn prepare(root: &Path) -> Result<()> {
    let Some(platform) = NativePlatform::current() else {
        if OS == "windows" || OS == "linux" {
            return Err(format!("Unsupported native DuckDB platform: {OS}/{ARCH}").into());
        }
        println!("Supply the pinned native library using DUCKDB_LIB_DIR on this platform");
        return Ok(());
    };
    let version = ENGINE_VERSION;
    let release = platform.release;
    let url = format!("https://install.duckdb.org/{version}/duckdb-shared-libs-{release}.tar.gz");
    let directory = directory(root);
    let files = platform.files;
    let marker = directory.join(".zipeek-prepared.json");
    if let Ok(bytes) = fs::read(&marker) {
        if let Ok(record) = serde_json::from_slice::<PreparedNativeDuckdb>(&bytes) {
            if record.source == url
                && files.iter().all(|name| {
                    hash_file(&directory.join(name)).is_ok_and(|(size, hash)| {
                        size > 0 && record.sha256.get(*name) == Some(&hash)
                    })
                })
            {
                println!("Reusing native DuckDB {version} in {}", directory.display());
                prepare_fts(&directory, platform.fts_source(version)).await?;
                return stage_fts(root, &directory);
            }
        }
    }
    let parent = directory
        .parent()
        .ok_or("Native DuckDB directory has no parent")?;
    fs::create_dir_all(parent)?;
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_nanos();
    let stage = parent.join(format!(".duckdb-stage-{}-{nonce}", process::id()));
    fs::create_dir(&stage)?;
    let result: Result<()> = async {
        let archive_path = stage.join("release.tar.gz");
        let mut archive = AsyncFile::create(&archive_path).await?;
        let client = Client::builder()
            .timeout(Duration::from_secs(300))
            .build()?;
        let mut response = client.get(&url).send().await?.error_for_status()?;
        let mut size = 0_u64;
        while let Some(chunk) = response.chunk().await? {
            size += chunk.len() as u64;
            if size > 512 * 1024 * 1024 {
                return Err("Native DuckDB download exceeds size limit".into());
            }
            archive.write_all(&chunk).await?;
        }
        archive.flush().await?;
        drop(archive);
        let output = stage.join("libraries");
        fs::create_dir(&output)?;
        let mut tar = Archive::new(GzDecoder::new(fs::File::open(archive_path)?));
        let mut hashes = BTreeMap::new();
        for entry in tar.entries()? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !files.contains(&name) {
                continue;
            }
            if path != Path::new(name) && path != Path::new(".").join(name) {
                return Err(format!("Unexpected native library path: {}", path.display()).into());
            }
            if !entry.header().entry_type().is_file()
                || entry.size() == 0
                || entry.size() > 512 * 1024 * 1024
                || hashes.contains_key(name)
            {
                return Err(format!("Invalid native DuckDB archive entry: {name}").into());
            }
            let destination = output.join(name);
            let mut file = fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&destination)?;
            if io::copy(&mut entry, &mut file)? != entry.size() {
                return Err(format!("Incomplete native library: {name}").into());
            }
            drop(file);
            hashes.insert(name.to_owned(), hash_file(&destination)?.1);
        }
        drop(tar);
        if !files.iter().all(|name| hashes.contains_key(*name)) {
            return Err("Pinned DuckDB release is missing required libraries or header".into());
        }
        fs::write(
            output.join(".zipeek-prepared.json"),
            serde_json::to_vec_pretty(&PreparedNativeDuckdb {
                source: url.clone(),
                sha256: hashes,
            })?,
        )?;
        let backup = stage.join("previous");
        let had_previous = directory.exists();
        if had_previous {
            fs::rename(&directory, &backup)?;
        }
        if let Err(error) = fs::rename(&output, &directory) {
            if had_previous {
                fs::rename(&backup, &directory)?;
            }
            return Err(error.into());
        }
        println!(
            "Prepared native DuckDB {version} in {}",
            directory.display()
        );
        Ok(())
    }
    .await;
    if result.is_ok() || !stage.join("previous").exists() {
        fs::remove_dir_all(&stage)?;
    }
    result?;
    prepare_fts(&directory, platform.fts_source(version)).await?;
    stage_fts(root, &directory)
}

#[derive(Deserialize, Serialize)]
struct PreparedExtension {
    source: String,
    sha256: String,
}

async fn prepare_fts(directory: &Path, source: String) -> Result<()> {
    let path = directory.join("fts.duckdb_extension");
    let marker = directory.join(".zipeek-fts.json");
    if let Ok(bytes) = fs::read(&marker)
        && let Ok(record) = serde_json::from_slice::<PreparedExtension>(&bytes)
        && record.source == source
        && hash_file(&path)
            .is_ok_and(|(size, hash)| size > 0 && hash == record.sha256)
    {
        return Ok(());
    }
    const LIMIT: u64 = 64 * 1024 * 1024;
    let client = Client::builder()
        .timeout(Duration::from_secs(120))
        .build()?;
    let mut response = client.get(&source).send().await?.error_for_status()?;
    let mut compressed = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if compressed.len() as u64 + chunk.len() as u64 > LIMIT {
            return Err("FTS download exceeds size limit".into());
        }
        compressed.extend_from_slice(&chunk);
    }
    let mut decoded = Vec::new();
    GzDecoder::new(compressed.as_slice())
        .take(LIMIT + 1)
        .read_to_end(&mut decoded)?;
    if decoded.is_empty() || decoded.len() as u64 > LIMIT {
        return Err("Invalid FTS extension size".into());
    }
    let staged = directory.join("fts.duckdb_extension.staging");
    let mut file = AsyncFile::create(&staged).await?;
    file.write_all(&decoded).await?;
    file.flush().await?;
    drop(file);
    let sha256 = hash_file(&staged)?.1;
    if path.exists() {
        fs::remove_file(&path)?;
    }
    fs::rename(&staged, &path)?;
    fs::write(
        marker,
        serde_json::to_vec_pretty(&PreparedExtension { source, sha256 })?,
    )?;
    println!(
        "Prepared FTS extension in {} (signature checked by DuckDB when loaded)",
        path.display()
    );
    Ok(())
}

pub fn stage_prepared_fts(root: &Path) -> Result<()> {
    let Some(platform) = NativePlatform::current() else {
        if OS == "windows" || OS == "linux" {
            return Err(format!("Unsupported native DuckDB platform: {OS}/{ARCH}").into());
        }
        return Ok(());
    };
    let directory = directory(root);
    let marker = directory.join(".zipeek-fts.json");
    let expected = platform.fts_source(ENGINE_VERSION);
    let valid = fs::read(&marker)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<PreparedExtension>(&bytes).ok())
        .is_some_and(|record| {
            record.source == expected
                && hash_file(&directory.join("fts.duckdb_extension"))
                    .is_ok_and(|(size, hash)| size > 0 && hash == record.sha256)
        });
    if !valid {
        return Err("Prepared FTS resource is missing or mismatched; run cargo make prepare-native-duckdb".into());
    }
    stage_fts(root, &directory)
}

fn stage_fts(root: &Path, directory: &Path) -> Result<()> {
    let source = directory.join("fts.duckdb_extension");
    let destination = root.join("crates/zipeek-app/binaries/extensions/fts.duckdb_extension");
    fs::create_dir_all(destination.parent().ok_or("Missing extension directory")?)?;
    let expected = hash_file(&source)?;
    if hash_file(&destination).is_ok_and(|actual| actual == expected) {
        return Ok(());
    }
    fs::copy(&source, &destination)?;
    if hash_file(&destination)? != expected {
        return Err("Staged FTS checksum mismatch".into());
    }
    Ok(())
}
