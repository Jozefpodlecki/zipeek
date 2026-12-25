use std::io::ErrorKind;
use std::path::Component;
use std::{
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
};

use super::error::*;

pub fn directory(root: &Path, relative: &Path) -> Result<PathBuf> {
    let mut path = root.to_owned();
    for component in relative.components() {
        if !matches!(component, Component::Normal(_)) {
            return Err(DownloadError::Invalid("Unsafe model directory".into()));
        }
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
                return Err(DownloadError::Invalid(
                    "Model directory is not a regular directory".into(),
                ));
            }
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => fs::create_dir(&path)?,
            Err(error) => return Err(error.into()),
        }
    }
    Ok(path)
}

pub fn regular(path: &Path) -> Result<Option<u64>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_file() => Err(
            DownloadError::Invalid("Model asset is not a regular file".into()),
        ),
        Ok(metadata) => Ok(Some(metadata.len())),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

pub fn lock(root: &Path) -> Result<File> {
    fs::create_dir_all(root)?;
    let path = root.join("desktop-operation.lock");
    regular(&path)?;
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    file.try_lock().map_err(|error| match error {
        fs::TryLockError::WouldBlock => DownloadError::Busy,
        fs::TryLockError::Error(error) => error.into(),
    })?;
    Ok(file)
}
