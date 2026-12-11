mod error;
mod vocabulary_cache;
pub use vocabulary_cache::{VocabularyImageAdmission, VocabularyImageRequest, forget_vocabulary_image, resolve_vocabulary};
pub(crate) use vocabulary_cache::{CacheKey, VocabularyImageCache};
use crate::image::ImageService;
pub use error::ImageGenerationError;
use gloo::net::http::Request;

pub const DEFAULT_URL: &str = "http://127.0.0.1:1431";

pub fn validate_api_url(url: &str) -> Result<&str, &'static str> {
    let url = url.trim().trim_end_matches('/');
    if !(url.starts_with("http://") || url.starts_with("https://"))
        || url.contains(char::is_whitespace)
        || url.contains('?')
        || url.contains('#')
    {
        return Err("Enter an HTTP or HTTPS URL without query parameters");
    }
    if url.split_once("://").is_some_and(|(_, address)| {
        address
            .split('/')
            .next()
            .is_some_and(|authority| authority.contains('@'))
    }) {
        return Err("Image server URLs must not contain embedded credentials");
    }
    if url
        .trim_start_matches("http://")
        .trim_start_matches("https://")
        .is_empty()
    {
        return Err("An image server hostname is required");
    }
    Ok(url)
}

mod client;
pub use client::generate;

/// Optional work never queues behind another optional job in this application
/// instance. Keep the ticket until the provider returns, even when the owning
/// exercise no longer needs the result. This is not provider cancellation.
pub async fn generate_contextual(
    image: &ImageService,
    api_url: &str,
    prompt: &str,
) -> Result<Option<String>, ImageGenerationError> {
    let Some(_ticket) = image.try_contextual_image() else { return Ok(None); };
    generate(image, api_url, prompt).await.map(Some)
}

#[derive(serde::Deserialize)]
struct ImageHealth {
    status: String,
    backend: String,
}

pub fn describe_backend(backend: &str) -> Result<String, String> {
    match backend {
        "sdxl" => Ok("SDXL ready".to_owned()),
        "placeholder" => Err("Preview-only backend: no AI images are generated. Start the SDXL service with its model files.".into()),
        other => Err(format!("Unsupported image backend: {other}")),
    }
}

pub(super) async fn require_image_backend(
    image: &ImageService,
    api_url: &str,
) -> Result<String, String> {
    let backend = if image.desktop_mode() {
        image.health().await.map_err(|error| error.to_string())?
    } else {
        let base = validate_api_url(api_url).map_err(str::to_owned)?;
        let response = Request::get(&format!("{base}/health"))
            .send()
            .await
            .map_err(|error| error.to_string())?;
        if !response.ok() {
            return Err(format!(
                "Image service health check returned HTTP {}",
                response.status()
            ));
        }
        let health: ImageHealth = response
            .json()
            .await
            .map_err(|error| format!("Invalid image service health response: {error}"))?;
        if health.status != "ok" {
            return Err("Image service is not ready".into());
        }
        health.backend
    };
    describe_backend(&backend)
}

pub async fn check_health(image: &ImageService, api_url: &str) -> Result<String, String> {
    require_image_backend(image, api_url).await
}

pub fn release_preview(url: &str) {
    crate::image::release_blob_url(url);
}
