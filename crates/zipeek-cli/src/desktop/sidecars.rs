use crate::database::installed_native_dictionary;
use crate::integrity::hash_file as hash_dictionary_file;
use crate::native::duckdb::{directory as duckdb_directory, runtime_library, stage_prepared_fts};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use std::env::consts::EXE_SUFFIX;
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::Command,
};

const SERVERS: [&str; 3] = ["zipeek-ai-server", "zipeek-image-server", "zipeek-tts-stt"];

fn host_triple(output: &str) -> io::Result<&str> {
    output
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::trim))
        .filter(|triple| {
            !triple.is_empty()
                && triple
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "rustc -vV did not report a valid host triple",
            )
        })
}

fn stage_paths(root: &Path, release: bool, triple: &str) -> [(PathBuf, PathBuf); 3] {
    let profile = if release { "release" } else { "debug" };
    let exe = EXE_SUFFIX;
    let source_dir = root.join("target").join(triple).join(profile);
    let destination_dir = root.join("crates/zipeek-app/binaries");
    SERVERS.map(|server| {
        (
            source_dir.join(format!("{server}{exe}")),
            destination_dir.join(format!("{server}-{triple}{exe}")),
        )
    })
}

fn files_match(source: &Path, destination: &Path) -> io::Result<bool> {
    let source_metadata = fs::metadata(source)?;
    let destination_metadata = match fs::metadata(destination) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(error),
    };
    if !source_metadata.is_file()
        || !destination_metadata.is_file()
        || source_metadata.len() != destination_metadata.len()
    {
        return Ok(false);
    }
    let mut source_reader = io::BufReader::new(fs::File::open(source)?);
    let mut destination_reader = io::BufReader::new(fs::File::open(destination)?);
    let mut source_chunk = [0_u8; 64 * 1024];
    let mut destination_chunk = [0_u8; 64 * 1024];
    loop {
        let count = source_reader.read(&mut source_chunk)?;
        if count == 0 {
            return Ok(destination_reader.read(&mut destination_chunk[..1])? == 0);
        }
        destination_reader.read_exact(&mut destination_chunk[..count])?;
        if source_chunk[..count] != destination_chunk[..count] {
            return Ok(false);
        }
    }
}

fn stage_file(source: &Path, destination: &Path) -> io::Result<bool> {
    if files_match(source, destination)? {
        return Ok(false);
    }
    fs::copy(source, destination).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "Cannot stage {} to {}: {error}. On Windows, close running Zipeek processes before rebuilding sidecars.",
                source.display(),
                destination.display(),
            ),
        )
    })?;
    Ok(true)
}

fn stage_executable(source: &Path, destination: &Path) -> io::Result<bool> {
    let copied = stage_file(source, destination)?;
    #[cfg(unix)]
    {
        let desired = (fs::metadata(source)?.permissions().mode() & 0o777) | 0o100;
        let current = fs::metadata(destination)?.permissions();
        if current.mode() & 0o7777 != desired {
            fs::set_permissions(destination, fs::Permissions::from_mode(desired))?;
            return Ok(true);
        }
    }
    Ok(copied)
}

pub fn stage(root: &Path, release: bool, resources_only: bool) -> io::Result<()> {
    if resources_only {
        return stage_resources(root);
    }
    let rustc = Command::new("rustc").arg("-vV").output()?;
    if !rustc.status.success() {
        return Err(io::Error::other(format!(
            "rustc -vV failed: {}",
            String::from_utf8_lossy(&rustc.stderr)
        )));
    }
    let output = String::from_utf8(rustc.stdout)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let triple = host_triple(&output)?;
    let paths = stage_paths(root, release, triple);
    for (source, _) in &paths {
        let metadata = fs::metadata(source).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!(
                    "{}: {error}. Run cargo make desktop-servers-build-release first.",
                    source.display()
                ),
            )
        })?;
        if !metadata.is_file() || metadata.len() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Sidecar binary is missing or empty: {}", source.display()),
            ));
        }
    }
    stage_resources(root)?;
    for (source, destination) in paths {
        if stage_executable(&source, &destination)? {
            println!("Staged {} -> {}", source.display(), destination.display());
        }
    }
    Ok(())
}

fn require_no_dictionary_wal(path: &Path) -> io::Result<()> {
    let mut wal = path.as_os_str().to_os_string();
    wal.push(".wal");
    let wal = PathBuf::from(wal);
    match fs::symlink_metadata(&wal) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
        Ok(_) => Err(io::Error::other(format!(
            "Dictionary WAL exists at {}. Close Zipeek, checkpoint the matching database or preserve a rejected WAL before replacing dictionary files.",
            wal.display()
        ))),
    }
}

fn stage_resources(root: &Path) -> io::Result<()> {
    stage_prepared_fts(root).map_err(|error| io::Error::other(error.to_string()))?;
    let dictionary =
        installed_native_dictionary(root).map_err(|error| io::Error::other(error.to_string()))?;
    fs::create_dir_all(root.join("crates/zipeek-app/binaries"))?;
    let dictionary_dir = root.join("crates/zipeek-app/binaries/dictionary");
    fs::create_dir_all(&dictionary_dir)?;
    let installed_dictionary = dictionary_dir.join("hanzi.duckdb");
    require_no_dictionary_wal(&dictionary.path)?;
    if !files_match(&dictionary.path, &installed_dictionary)? {
        require_no_dictionary_wal(&installed_dictionary)?;
        let staged = dictionary_dir.join("hanzi.duckdb.staging");
        fs::copy(&dictionary.path, &staged)?;
        let staged_hash =
            hash_dictionary_file(&staged).map_err(|error| io::Error::other(error.to_string()))?;
        if staged_hash.0 != dictionary.size_bytes || staged_hash.1 != dictionary.sha256 {
            return Err(io::Error::other(
                "Staged native dictionary checksum mismatch",
            ));
        }
        fs::rename(&staged, &installed_dictionary)?;
    }
    if let Some(library) = runtime_library() {
        let source = duckdb_directory(root).join(library);
        if !source.is_file() || fs::metadata(&source)?.len() == 0 {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "Native DuckDB runtime missing: {}. Run cargo make prepare-native-duckdb before desktop staging.",
                    source.display(),
                ),
            ));
        }
        let output = root.join("crates/zipeek-app/binaries").join(library);
        if stage_file(&source, &output)? {
            println!("Staged {} -> {}", source.display(), output.display());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;

    #[test]
    fn unchanged_sidecar_is_not_rewritten() {
        let directory = temp_dir().join(format!(
            "zipeek-sidecar-copy-{}-{}",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(&directory).unwrap();
        let source = directory.join("source.exe");
        let destination = directory.join("destination.exe");
        fs::write(&source, b"same executable").unwrap();
        assert!(stage_file(&source, &destination).unwrap());
        assert!(!stage_file(&source, &destination).unwrap());
        fs::write(&source, b"updated executable").unwrap();
        assert!(stage_file(&source, &destination).unwrap());
        assert_eq!(fs::read(destination).unwrap(), b"updated executable");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn dictionary_staging_refuses_existing_wal() {
        let directory = temp_dir().join(format!(
            "zipeek-stage-wal-{}-{}",
            id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let dictionary = directory.join("hanzi.duckdb");
        let wal = directory.join("hanzi.duckdb.wal");
        fs::write(&dictionary, b"dictionary").unwrap();
        assert!(require_no_dictionary_wal(&dictionary).is_ok());
        fs::write(&wal, b"wal").unwrap();
        assert!(require_no_dictionary_wal(&dictionary).is_err());
        assert_eq!(fs::read(&wal).unwrap(), b"wal");
        assert_eq!(fs::read(&dictionary).unwrap(), b"dictionary");
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn reads_host_triple() {
        assert_eq!(
            host_triple("rustc 1.90.0\nhost: x86_64-pc-windows-msvc\n").unwrap(),
            "x86_64-pc-windows-msvc"
        );
        assert!(host_triple("rustc 1.90.0\n").is_err());
        assert!(host_triple("host: wrong/path\n").is_err());
    }

    #[test]
    fn stages_expected_names_for_release() {
        let paths = stage_paths(Path::new("workspace"), true, "x86_64-pc-windows-msvc");
        assert!(paths[0].0.to_string_lossy().contains("target"));
        assert!(
            paths[0]
                .1
                .to_string_lossy()
                .contains("zipeek-ai-server-x86_64-pc-windows-msvc")
        );
        assert!(
            paths[2]
                .1
                .to_string_lossy()
                .contains("zipeek-tts-stt-x86_64-pc-windows-msvc")
        );
        assert!(
            paths[1]
                .1
                .to_string_lossy()
                .contains("zipeek-image-server-x86_64-pc-windows-msvc")
        );
    }
}
