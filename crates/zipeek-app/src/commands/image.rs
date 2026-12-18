use tauri::{State, command};

use super::error::CommandError;
use zipeek_native::services::image::*;

#[command]
pub async fn image_health(service: State<'_, NativeImage>) -> Result<ServiceHealth, CommandError> {
    Ok(service.health().await?)
}

#[command]
pub async fn image_generate(
    prompt: String,
    service: State<'_, NativeImage>,
) -> Result<StoredImage, CommandError> {
    Ok(service.generate(prompt).await?)
}
