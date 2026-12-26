use std::{
    fs::{self, Metadata},
    path::{Path, PathBuf},
    time::SystemTime,
};

pub(super) fn is_mismatch(error: &str) -> bool {
    error.starts_with("Attach dictionary ")
        && error.contains("Failure while replaying WAL file")
        && error.contains("WAL does not match database file.")
}

fn wal_path(path: &Path) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(".wal");
    PathBuf::from(name)
}

#[derive(PartialEq, Eq)]
struct FileStamp {
    length: u64,
    modified: SystemTime,
}

fn stamp(path: &Path) -> Result<FileStamp, String> {
    let metadata: Metadata = fs::symlink_metadata(path)
        .map_err(|error| format!("Inspect {}: {error}", path.display()))?;
    if !metadata.file_type().is_file() {
        return Err(format!("Not a regular file: {}", path.display()));
    }
    Ok(FileStamp {
        length: metadata.len(),
        modified: metadata.modified().map_err(|error| error.to_string())?,
    })
}

pub(super) struct RecoveryCandidate {
    path: PathBuf,
    canonical: PathBuf,
    database: FileStamp,
    wal: FileStamp,
}

impl RecoveryCandidate {
    pub(super) fn capture(path: &Path, personal: Option<&Path>) -> Result<Self, String> {
        if path.file_name().and_then(|name| name.to_str()) != Some("hanzi.duckdb") {
            return Err("WAL recovery is limited to hanzi.duckdb".into());
        }
        let database = stamp(path)?;
        let wal = stamp(&wal_path(path))?;
        let canonical = fs::canonicalize(path).map_err(|error| error.to_string())?;
        if personal
            .and_then(|path| fs::canonicalize(path).ok())
            .as_ref()
            == Some(&canonical)
        {
            return Err("WAL recovery cannot target personal data".into());
        }
        Ok(Self {
            path: path.to_path_buf(),
            canonical,
            database,
            wal,
        })
    }

    pub(super) fn remove(&self, current: &Path) -> Result<PathBuf, String> {
        let source = wal_path(&self.path);
        if current != self.path
            || fs::canonicalize(current).map_err(|error| error.to_string())? != self.canonical
            || stamp(current)? != self.database
            || stamp(&source)? != self.wal
        {
            return Err(
                "Dictionary or WAL changed since the failed open; retry initialization first"
                    .into(),
            );
        }
        fs::remove_file(&source)
            .map_err(|error| format!("Remove dictionary WAL {}: {error}", source.display()))?;
        Ok(source)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{process, time::UNIX_EPOCH};

    #[test]
    fn classifies_only_dictionary_attach_mismatch() {
        assert!(is_mismatch(
            "Attach dictionary hanzi.duckdb: IO Error: Failure while replaying WAL file: WAL does not match database file. (code 1004)"
        ));
        assert!(!is_mismatch(
            "Open personal database: Failure while replaying WAL file: WAL does not match database file."
        ));
        assert!(!is_mismatch(
            "Attach dictionary hanzi.duckdb: Failure while replaying WAL file: checksum failed"
        ));
    }

    #[test]
    fn remove_only_dictionary_wal_and_reject_changed_candidate() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("zipeek-wal-{}-{nonce}", process::id()));
        fs::create_dir(&root).unwrap();
        let path = root.join("hanzi.duckdb");
        let wal = wal_path(&path);
        let personal = root.join("zipeek-personal.duckdb");
        fs::write(&path, b"dictionary").unwrap();
        fs::write(&wal, b"old wal").unwrap();
        fs::write(&personal, b"personal").unwrap();
        fs::write(wal_path(&personal), b"personal wal").unwrap();
        assert!(RecoveryCandidate::capture(&personal, Some(&personal)).is_err());
        let candidate = RecoveryCandidate::capture(&path, Some(&personal)).unwrap();
        fs::write(&wal, b"changed wal").unwrap();
        assert!(candidate.remove(&path).is_err());
        let candidate = RecoveryCandidate::capture(&path, Some(&personal)).unwrap();
        let removed = candidate.remove(&path).unwrap();
        assert_eq!(removed, wal);
        assert!(!wal.exists());
        assert_eq!(fs::read(&path).unwrap(), b"dictionary");
        assert_eq!(fs::read(wal_path(&personal)).unwrap(), b"personal wal");
        fs::remove_dir_all(root).unwrap();
    }
}
