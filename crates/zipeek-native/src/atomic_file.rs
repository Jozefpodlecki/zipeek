use std::{
    fs::{self, OpenOptions},
    io::{ErrorKind, Write},
    path::PathBuf,
};

pub(crate) struct AtomicFile(PathBuf);

impl AtomicFile {
    pub(crate) fn new(path: PathBuf) -> Result<Self, String> {
        let parent = path.parent().ok_or("Native file has no parent directory")?;
        fs::create_dir_all(parent)
            .map_err(|error| format!("Create native storage directory: {error}"))?;
        Ok(Self(path))
    }

    pub(crate) fn read(&self) -> Result<Option<Vec<u8>>, String> {
        match fs::read(&self.0) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
            Err(error) => Err(format!("Read native file: {error}")),
        }
    }

    pub(crate) fn replace(&self, bytes: &[u8]) -> Result<(), String> {
        let temporary = self.0.with_added_extension("pending");
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(&temporary)
            .map_err(|error| format!("Open native staging file: {error}"))?;
        file.write_all(bytes)
            .and_then(|_| file.sync_all())
            .map_err(|error| format!("Write native staging file: {error}"))?;
        drop(file);
        fs::rename(&temporary, &self.0).map_err(|error| format!("Replace native file: {error}"))
    }
}
