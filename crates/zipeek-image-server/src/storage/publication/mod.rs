use std::fs::{self, File, OpenOptions};
use std::io::{Error, ErrorKind, Read, Result, Write};
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::{ImageStore, StoredImage};

const PENDING_PREFIX: &str = ".pending-image-";
const READY: &[u8] = b"zipeek-image-publication-v1";

#[derive(Clone, Copy, PartialEq, Eq)]
enum PublicationMode {
    Fresh,
    Recovery,
}

struct StagedImage {
    directory: PathBuf,
    image: PathBuf,
    metadata: PathBuf,
    ready: PathBuf,
}

impl StagedImage {
    fn new(directory: PathBuf) -> Self {
        Self {
            image: directory.join("image"),
            metadata: directory.join("metadata"),
            ready: directory.join("ready"),
            directory,
        }
    }

    fn prepare(&self, image: &StoredImage, data: &[u8]) -> Result<()> {
        let metadata = serde_json::to_vec_pretty(image).map_err(Error::other)?;
        write_staged(&self.image, data)?;
        write_staged(&self.metadata, &metadata)?;
        write_staged(&self.ready, READY)
    }

    fn recover(&self, store: &ImageStore, expected_id: Uuid) -> Result<()> {
        if !regular_file(&self.ready)? || fs::read(&self.ready)? != READY {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "invalid publication marker",
            ));
        }
        if !regular_file(&self.image)? || !regular_file(&self.metadata)? {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "invalid staged image record",
            ));
        }
        let image: StoredImage =
            serde_json::from_slice(&fs::read(&self.metadata)?).map_err(Error::other)?;
        if image.id != expected_id {
            return Err(Error::new(
                ErrorKind::InvalidData,
                "staged image identity mismatch",
            ));
        }
        self.publish(store, &image, PublicationMode::Recovery)
    }

    fn publish(
        &self,
        store: &ImageStore,
        image: &StoredImage,
        mode: PublicationMode,
    ) -> Result<()> {
        let extension = ImageStore::extension(&image.media_type)?;
        let image_path = store.path(image.id, extension);
        let metadata_path = store.path(image.id, "json");
        let other_extension = if extension == "png" { "svg" } else { "png" };
        if path_exists(&store.path(image.id, other_extension))? {
            return Err(conflict());
        }
        if path_exists(&metadata_path)? {
            return if mode == PublicationMode::Recovery
                && equal_files(&self.metadata, &metadata_path)?
                && equal_files(&self.image, &image_path)?
            {
                Ok(())
            } else {
                Err(conflict())
            };
        }
        let created_image = match fs::hard_link(&self.image, &image_path) {
            Ok(()) => true,
            Err(error)
                if mode == PublicationMode::Recovery
                    && error.kind() == ErrorKind::AlreadyExists =>
            {
                if !equal_files(&self.image, &image_path)? {
                    return Err(conflict());
                }
                false
            }
            Err(error) => return Err(error),
        };
        if let Err(error) = fs::hard_link(&self.metadata, &metadata_path) {
            if created_image && let Err(cleanup) = fs::remove_file(&image_path) {
                tracing::error!(
                    %cleanup,
                    path = %image_path.display(),
                    "Image rollback failed"
                );
            }
            return Err(error);
        }
        Ok(())
    }

    fn cleanup(&self) {
        for path in [&self.ready, &self.image, &self.metadata] {
            match fs::remove_file(path) {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::NotFound => {}
                Err(error) => tracing::warn!(
                    %error,
                    path = %path.display(),
                    "Staged image file cleanup failed"
                ),
            }
        }
        if let Err(error) = fs::remove_dir(&self.directory) {
            tracing::warn!(
                %error,
                path = %self.directory.display(),
                "Staged image cleanup failed"
            );
        }
    }
}

fn publication_lock(store: &ImageStore) -> Result<File> {
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(store.root.join(".publication.lock"))?;
    file.lock()?;
    Ok(file)
}

fn write_staged(path: &Path, data: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(data)?;
    file.sync_all()
}

fn path_exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn regular_file(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) => Ok(metadata.is_file()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}

fn equal_files(left: &Path, right: &Path) -> Result<bool> {
    if !regular_file(left)? || !regular_file(right)? {
        return Ok(false);
    }
    let mut left = File::open(left)?;
    let mut right = File::open(right)?;
    let mut remaining = left.metadata()?.len();
    if remaining != right.metadata()?.len() {
        return Ok(false);
    }
    let mut left_bytes = [0; 8192];
    let mut right_bytes = [0; 8192];
    while remaining > 0 {
        let count = remaining.min(left_bytes.len() as u64) as usize;
        left.read_exact(&mut left_bytes[..count])?;
        right.read_exact(&mut right_bytes[..count])?;
        if left_bytes[..count] != right_bytes[..count] {
            return Ok(false);
        }
        remaining -= count as u64;
    }
    Ok(true)
}

fn conflict() -> Error {
    Error::new(ErrorKind::AlreadyExists, "image identity already exists")
}

pub fn put(store: &ImageStore, image: &StoredImage, data: &[u8]) -> Result<()> {
    ImageStore::extension(&image.media_type)?;
    let _lock = publication_lock(store)?;
    for extension in ["json", "png", "svg"] {
        if path_exists(&store.path(image.id, extension))? {
            return Err(conflict());
        }
    }
    let directory = store.root.join(format!("{PENDING_PREFIX}{}", image.id));
    fs::create_dir(&directory)?;
    let staged = StagedImage::new(directory);
    let result = staged
        .prepare(image, data)
        .and_then(|()| staged.publish(store, image, PublicationMode::Fresh));
    staged.cleanup();
    result
}

pub fn recover(store: &ImageStore) -> Result<()> {
    let _lock = publication_lock(store)?;
    for entry in fs::read_dir(store.root.as_ref())? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let Some(id) = name
            .to_str()
            .and_then(|name| name.strip_prefix(PENDING_PREFIX))
        else {
            continue;
        };
        let Ok(id) = Uuid::parse_str(id) else {
            continue;
        };
        let staged = StagedImage::new(entry.path());
        match staged.recover(store, id) {
            Ok(()) => staged.cleanup(),
            Err(error) => tracing::warn!(
                %error,
                path = %staged.directory.display(),
                "Interrupted image publication retained for inspection"
            ),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests;
