use serde::Serialize;
use thiserror::Error;
use zipeek_image_server::protocol::{ImageErrorCode, ImageErrorResponse};

#[derive(Debug, Error, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum ImageError {
    #[error("Image prompt must contain 1 to 500 characters")]
    InvalidPrompt,
    #[error("Image service is unavailable: {0}")]
    Transport(String),
    #[error("Image service is not ready")]
    NotReady,
    #[error("Image service rejected the image prompt or dimensions")]
    InvalidRequest,
    #[error(
        "Image service is in preview-only mode. Start the SDXL backend with model files before generating images."
    )]
    PreviewOnly,
    #[error("Unsupported image generation backend: {0}")]
    UnsupportedBackend(String),
    #[error("Image generation queue is full")]
    QueueFull,
    #[error("Image job was not found")]
    JobNotFound,
    #[error("Generated image was not found")]
    ImageNotFound,
    #[error("Image generation timed out; the server job may still be running")]
    Timeout,
    #[error("Image generation failed: {0}")]
    GenerationFailed(String),
    #[error("{0}")]
    Http(String),
    #[error("Invalid image service response: {0}")]
    InvalidResponse(String),
    #[error("Image operation stopped unexpectedly")]
    TaskFailed,
}

impl ImageError {
    pub(super) fn from_http(status: u16, bytes: &[u8]) -> Self {
        let Ok(response) = serde_json::from_slice::<ImageErrorResponse>(bytes) else {
            return Self::Http(format!("Image service returned HTTP {status}"));
        };
        match (status, response.code) {
            (429, ImageErrorCode::QueueFull) => Self::QueueFull,
            (404, ImageErrorCode::JobNotFound) => Self::JobNotFound,
            (404, ImageErrorCode::ImageNotFound) => Self::ImageNotFound,
            (400, ImageErrorCode::InvalidRequest) => Self::InvalidRequest,
            _ => Self::Http(format!("Image service returned HTTP {status}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_structured_http_errors_without_leaking_server_content() {
        let body = br#"{"code":"queue_full","error":"image job queue is full"}"#;
        assert!(matches!(
            ImageError::from_http(429, body),
            ImageError::QueueFull
        ));
        assert!(
            matches!(ImageError::from_http(500, b"private response"), ImageError::Http(ref code) if code == "Image service returned HTTP 500")
        );
    }

    #[test]
    fn error_serialization_produces_typed_tauri_ipc_response() {
        assert_eq!(
            serde_json::to_value(ImageError::QueueFull).unwrap(),
            serde_json::json!({"kind":"queue_full"}),
        );
        assert_eq!(
            serde_json::to_value(ImageError::GenerationFailed("GPU failure".into())).unwrap(),
            serde_json::json!({"kind":"generation_failed","details":"GPU failure"}),
        );
    }
}
