use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::process::Command;
use std::{
    collections::BTreeMap,
    env::var_os,
    fs, io,
    path::{Path, PathBuf},
};

#[derive(Deserialize, Serialize)]
struct PreparedNativeDuckdb {
    source: String,
    sha256: BTreeMap<String, String>,
}

pub fn directory(root: &Path) -> PathBuf {
    var_os("DUCKDB_LIB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(crate::cli::NATIVE_DUCKDB_ROOT))
}

#[cfg(windows)]
pub fn configure_runtime(command: &mut Command, root: &Path) -> io::Result<()> {
    let directory = directory(root);
    if !directory.join("duckdb.dll").is_file() || !directory.join("duckdb.lib").is_file() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!(
                "Native DuckDB is missing in {}; run cargo make prepare-native-duckdb",
                directory.display()
            ),
        ));
    }
    let existing = var_os("PATH").unwrap_or_default();
    let paths = std::iter::once(directory).chain(std::env::split_paths(&existing));
    command.env(
        "PATH",
        std::env::join_paths(paths).map_err(io::Error::other)?,
    );
    Ok(())
}

pub async fn prepare(root: &Path) -> crate::error::Result<()> {
    if !cfg!(windows) {
        println!(
            "Native DuckDB preparation is Windows-only; supply the pinned native library using DUCKDB_LIB_DIR on other platforms"
        );
        return Ok(());
    }
    let platform = match std::env::consts::ARCH {
        "x86_64" => "windows-amd64",
        "aarch64" => "windows-arm64",
        other => return Err(format!("Unsupported native DuckDB architecture: {other}").into()),
    };
    let version = zipeek_assets::policy::ENGINE_VERSION;
    let url = format!("https://install.duckdb.org/{version}/duckdb-shared-libs-{platform}.tar.gz");
    let directory = root.join(crate::cli::NATIVE_DUCKDB_ROOT);
    let files = ["duckdb.dll", "duckdb.lib", "duckdb.h"];
    let marker = directory.join(".zipeek-prepared.json");
    if let Ok(bytes) = fs::read(&marker) {
        if let Ok(record) = serde_json::from_slice::<PreparedNativeDuckdb>(&bytes) {
            if record.source == url
                && files.iter().all(|name| {
                    crate::integrity::hash_file(&directory.join(name)).is_ok_and(|(size, hash)| {
                        size > 0 && record.sha256.get(*name) == Some(&hash)
                    })
                })
            {
                println!("Reusing native DuckDB {version} in {}", directory.display());
                return Ok(());
            }
        }
    }
    let parent = directory
        .parent()
        .ok_or("Native DuckDB directory has no parent")?;
    fs::create_dir_all(parent)?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_nanos();
    let stage = parent.join(format!(".duckdb-stage-{}-{nonce}", std::process::id()));
    fs::create_dir(&stage)?;
    let result: crate::error::Result<()> = async {
        use tokio::io::AsyncWriteExt;
        let archive_path = stage.join("release.tar.gz");
        let mut archive = tokio::fs::File::create(&archive_path).await?;
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(300))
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
        let mut tar =
            tar::Archive::new(flate2::read::GzDecoder::new(fs::File::open(archive_path)?));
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
            hashes.insert(
                name.to_owned(),
                crate::integrity::hash_file(&destination)?.1,
            );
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
    result
}
