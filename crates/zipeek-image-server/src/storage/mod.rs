use serde::{Deserialize, Serialize};
use std::io::{Error as IoError, ErrorKind, Result as IoResult};
use std::{path::PathBuf, sync::Arc};
use uuid::Uuid;

mod publication;

#[cfg(test)]
mod tests;

#[derive(Clone)]
pub struct ImageStore {
    root: Arc<PathBuf>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredImage {
    pub id: Uuid,
    pub media_type: String,
    pub prompt: String,
    pub width: u32,
    pub height: u32,
}

impl ImageStore {
    pub async fn new(root: PathBuf) -> Result<Self, IoError> {
        tokio::fs::create_dir_all(&root).await?;
        let store = Self {
            root: Arc::new(root),
        };
        let recovery_store = store.clone();
        tokio::task::spawn_blocking(move || publication::recover(&recovery_store))
            .await
            .map_err(IoError::other)??;
        Ok(store)
    }

    fn extension(media_type: &str) -> IoResult<&'static str> {
        match media_type {
            "image/png" => Ok("png"),
            "image/svg+xml" => Ok("svg"),
            _ => Err(IoError::new(
                ErrorKind::InvalidInput,
                "unsupported image media type",
            )),
        }
    }

    fn path(&self, id: Uuid, extension: &str) -> PathBuf {
        self.root.join(format!("{id}.{extension}"))
    }

    pub async fn put(&self, image: &StoredImage, data: &[u8]) -> IoResult<()> {
        let store = self.clone();
        let image = image.clone();
        let data = data.to_vec();
        tokio::task::spawn_blocking(move || publication::put(&store, &image, &data))
            .await
            .map_err(IoError::other)?
    }

    pub async fn get(&self, id: Uuid) -> IoResult<Option<(StoredImage, Vec<u8>)>> {
        let metadata = match tokio::fs::read(self.path(id, "json")).await {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e),
        };
        let image: StoredImage = serde_json::from_slice(&metadata).map_err(IoError::other)?;
        if image.id != id {
            return Err(IoError::new(
                ErrorKind::InvalidData,
                "image metadata identity mismatch",
            ));
        }
        let data = tokio::fs::read(self.path(id, Self::extension(&image.media_type)?)).await?;
        Ok(Some((image, data)))
    }
}
