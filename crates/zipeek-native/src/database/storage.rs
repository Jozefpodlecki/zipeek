use super::DatabaseError;
use std::path;
#[cfg(target_os = "windows")]
use std::{
    ffi::OsString,
    path::{Component, Prefix},
};
use std::{
    fs::{Metadata, metadata},
    io::ErrorKind,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};
use zipeek_db::contracts::DatabaseStorageInfo;
#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
use std::process::Command;

fn file_metadata(path: &Path) -> Result<Option<Metadata>, DatabaseError> {
    match metadata(path) {
        Ok(info) if info.is_file() => Ok(Some(info)),
        Ok(_) => Err(DatabaseError::Operation(format!(
            "Not a file: {}",
            path.display()
        ))),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(DatabaseError::Operation(format!(
            "{}: {error}",
            path.display()
        ))),
    }
}

pub(super) fn inspect(path: &Path, writable: bool) -> Result<DatabaseStorageInfo, DatabaseError> {
    let path = path::absolute(path).map_err(|error| DatabaseError::Operation(error.to_string()))?;
    let info = file_metadata(&path)?;
    let mut wal_path = path.as_os_str().to_os_string();
    wal_path.push(".wal");
    let wal = file_metadata(&PathBuf::from(wal_path))?;
    Ok(DatabaseStorageInfo {
        path: path.display().to_string(),
        exists: info.is_some(),
        size_bytes: info.as_ref().map(Metadata::len),
        wal_size_bytes: wal.as_ref().map(Metadata::len),
        writable,
        modified_unix_seconds: info.and_then(|info| {
            info.modified()
                .ok()?
                .duration_since(UNIX_EPOCH)
                .ok()
                .map(|time| time.as_secs())
        }),
    })
}

#[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
pub(super) fn reveal(path: &Path) -> Result<(), DatabaseError> {
    let path = path::absolute(path).map_err(|error| DatabaseError::Operation(error.to_string()))?;
    let directory = path
        .parent()
        .ok_or_else(|| DatabaseError::Operation("Invalid database location".into()))?;
    if !directory.is_dir() {
        return Err(DatabaseError::Operation(
            "Database directory does not exist yet".into(),
        ));
    }
    #[cfg(target_os = "windows")]
    let result = if path.is_file() {
        Command::new("explorer.exe")
            .arg("/select,")
            .arg(explorer_path(&path))
            .spawn()
    } else {
        Command::new("explorer.exe")
            .arg(explorer_path(directory))
            .spawn()
    };
    #[cfg(target_os = "macos")]
    let result = if path.is_file() {
        Command::new("open").arg("-R").arg(&path).spawn()
    } else {
        Command::new("open").arg(directory).spawn()
    };
    #[cfg(target_os = "linux")]
    let result = Command::new("xdg-open").arg(directory).spawn();
    result
        .map(|_| ())
        .map_err(|error| DatabaseError::Operation(error.to_string()))
}

#[cfg(target_os = "windows")]
fn explorer_path(path: &Path) -> PathBuf {
    let mut components = path.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        return path.to_path_buf();
    };
    let mut ordinary = match prefix.kind() {
        Prefix::VerbatimDisk(letter) => PathBuf::from(format!("{}:\\", char::from(letter))),
        Prefix::VerbatimUNC(server, share) => {
            let mut root = OsString::from(r"\\");
            root.push(server);
            root.push(r"\");
            root.push(share);
            root.push(r"\");
            PathBuf::from(root)
        }
        _ => return path.to_path_buf(),
    };
    for component in components {
        if !matches!(component, Component::RootDir) {
            ordinary.push(component.as_os_str());
        }
    }
    ordinary
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::fs;

    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn explorer_uses_ordinary_windows_paths() {
        assert_eq!(
            explorer_path(Path::new(r"\\?\C:\data\hanzi.duckdb")),
            PathBuf::from(r"C:\data\hanzi.duckdb")
        );
        assert_eq!(
            explorer_path(Path::new(r"\\?\UNC\server\share\hanzi.duckdb")),
            PathBuf::from(r"\\server\share\hanzi.duckdb")
        );
    }

    #[test]
    fn reports_database_and_wal_without_opening_or_modifying_them() {
        let directory = env::temp_dir().join(format!(
            "zipeek-storage-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&directory).unwrap();
        let path = directory.join("hanzi.duckdb");
        let wal = directory.join("hanzi.duckdb.wal");
        let missing = inspect(&path, false).unwrap();
        assert!(!missing.exists);
        assert_eq!(missing.wal_size_bytes, None);
        fs::write(&path, [1, 2, 3]).unwrap();
        fs::write(&wal, b"").unwrap();
        let present = inspect(&path, true).unwrap();
        assert!(present.exists && present.writable);
        assert_eq!(present.size_bytes, Some(3));
        assert_eq!(present.wal_size_bytes, Some(0));
        assert_eq!(std::fs::read(&path).unwrap(), vec![1, 2, 3]);
        assert!(inspect(&directory, false).is_err());
        fs::remove_dir_all(directory).unwrap();
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
pub(super) fn reveal(_path: &Path) -> Result<(), DatabaseError> {
    Err(DatabaseError::Operation("Reveal is unavailable on this platform".into()))
}
