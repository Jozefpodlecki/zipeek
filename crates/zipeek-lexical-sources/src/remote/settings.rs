use std::{
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Write},
    path::Path,
    process,
    time::{SystemTime, UNIX_EPOCH},
};

use super::RemoteEnabled;
use crate::SourceError;

impl RemoteEnabled {
    pub fn load(path: &Path) -> Result<Self, SourceError> {
        let file = match File::open(path) {
            Ok(file) => file,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(error.into()),
        };
        let mut bytes = Vec::new();
        file.take(129).read_to_end(&mut bytes)?;
        if bytes.len() > 128 {
            return Err(SourceError::Limit("Remote provider settings"));
        }
        Ok(serde_json::from_slice(&bytes)?)
    }

    pub fn save(self, path: &Path) -> Result<(), SourceError> {
        let directory = path.parent().ok_or_else(|| {
            SourceError::InvalidData("Remote provider settings path has no parent".into())
        })?;
        fs::create_dir_all(directory)?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| SourceError::InvalidData(error.to_string()))?
            .as_nanos();
        let staging = directory.join(format!(".remote-settings-{}-{nonce}", process::id()));
        let bytes = serde_json::to_vec(&self)?;
        let mut file = OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&staging)?;
        let result = (|| -> Result<(), SourceError> {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&staging, path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&staging);
        }
        result
    }
}
