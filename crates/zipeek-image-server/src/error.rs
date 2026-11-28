use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};

use crate::protocol::{ImageErrorCode, ImageErrorResponse};

#[derive(Debug)]
pub enum ApiError {
    InvalidRequest,
    QueueFull,
    JobNotFound,
    ImageNotFound,
    StorageFailure,
    InvalidMetadata,
}

impl ApiError {
    fn details(&self) -> (StatusCode, ImageErrorCode, &'static str) {
        match self {
            Self::InvalidRequest => (
                StatusCode::BAD_REQUEST,
                ImageErrorCode::InvalidRequest,
                "invalid prompt or dimensions",
            ),
            Self::QueueFull => (
                StatusCode::TOO_MANY_REQUESTS,
                ImageErrorCode::QueueFull,
                "image job queue is full",
            ),
            Self::JobNotFound => (
                StatusCode::NOT_FOUND,
                ImageErrorCode::JobNotFound,
                "job not found",
            ),
            Self::ImageNotFound => (
                StatusCode::NOT_FOUND,
                ImageErrorCode::ImageNotFound,
                "image not found",
            ),
            Self::StorageFailure => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ImageErrorCode::StorageFailure,
                "storage read failed",
            ),
            Self::InvalidMetadata => (
                StatusCode::INTERNAL_SERVER_ERROR,
                ImageErrorCode::InvalidMetadata,
                "invalid image metadata",
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, error) = self.details();
        (
            status,
            Json(ImageErrorResponse {
                code,
                error: error.to_owned(),
            }),
        )
            .into_response()
    }
}

#[derive(Debug)]
pub enum SdxlSetupError {
    InvalidSteps(usize),
    MissingFile {
        path: std::path::PathBuf,
        source: std::io::Error,
    },
    NotAFile(std::path::PathBuf),
    EmptyFile(std::path::PathBuf),
}

impl std::fmt::Display for SdxlSetupError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSteps(steps) => write!(
                f,
                "ZIPEEK_IMAGE_STEPS must be between 1 and 100 (got {steps})"
            ),
            Self::MissingFile { path, source } => write!(
                f,
                "required SDXL model file {} is unavailable: {source}",
                path.display()
            ),
            Self::NotAFile(path) => write!(f, "SDXL model path is not a file: {}", path.display()),
            Self::EmptyFile(path) => write!(f, "SDXL model file is empty: {}", path.display()),
        }
    }
}

impl std::error::Error for SdxlSetupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::MissingFile { source, .. } => Some(source),
            _ => None,
        }
    }
}
