use std::io::Error as IoError;
use std::io::ErrorKind;
use std::{
    env::temp_dir,
    fs::{self, OpenOptions},
    io::Write,
    path::PathBuf,
    process::id,
    time::{SystemTime, UNIX_EPOCH},
};

pub(crate) struct StagedCsv(PathBuf);

impl StagedCsv {
    pub(crate) fn new(bytes: &[u8]) -> Result<Self, IoError> {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(IoError::other)?
            .as_nanos();
        let path = temp_dir().join(format!("zipeek-input-{}-{nonce}.csv", id()));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let staged = Self(path);
        let written = file.write_all(bytes);
        drop(file);
        written?;
        Ok(staged)
    }
    pub(crate) fn escaped_path(&self) -> Result<String, IoError> {
        let path = self
            .0
            .to_str()
            .ok_or_else(|| IoError::new(ErrorKind::InvalidData, "CSV path is not UTF-8"))?;
        let normalized = if let Some(unc) = path.strip_prefix(r"\\?\UNC\") {
            format!("//{}", unc.replace('\\', "/"))
        } else {
            path.strip_prefix(r"\\?\")
                .unwrap_or(path)
                .replace('\\', "/")
        };
        Ok(normalized.replace('\'', "''"))
    }
}

impl Drop for StagedCsv {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_file(&self.0) {
            tracing::warn!(%error, "Could not remove staged source CSV");
        }
    }
}
