mod client;
mod error;
mod generation;
mod model;

pub use error::ImageError;
pub use model::StoredImage;

#[derive(Default)]
pub struct NativeImage;

impl NativeImage {
    pub fn new() -> Self {
        Self
    }

    pub async fn health(&self) -> Result<String, ImageError> {
        tauri::async_runtime::spawn_blocking(generation::health)
            .await
            .map_err(|_| ImageError::TaskFailed)?
    }

    pub async fn generate(&self, prompt: String) -> Result<StoredImage, ImageError> {
        tauri::async_runtime::spawn_blocking(move || generation::generate(&prompt))
            .await
            .map_err(|_| ImageError::TaskFailed)?
    }
}
