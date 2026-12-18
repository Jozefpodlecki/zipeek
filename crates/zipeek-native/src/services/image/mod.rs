mod client;
mod error;
mod generation;
mod model;

pub use error::ImageError;
pub use model::StoredImage;
pub use zipeek_local_tls::service::ServiceHealth;

#[derive(Default)]
pub struct NativeImage;

impl NativeImage {
    pub fn new() -> Self {
        Self
    }

    pub async fn health(&self) -> Result<ServiceHealth, ImageError> {
        tokio::task::spawn_blocking(generation::health)
            .await
            .map_err(|_| ImageError::TaskFailed)?
    }

    pub async fn generate(&self, prompt: String) -> Result<StoredImage, ImageError> {
        tokio::task::spawn_blocking(move || generation::generate(&prompt))
            .await
            .map_err(|_| ImageError::TaskFailed)?
    }
}
