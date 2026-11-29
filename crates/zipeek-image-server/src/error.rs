use std::error::Error as StdError;
use std::io::Error as IoError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::path::PathBuf;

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
        path: PathBuf,
        source: IoError,
    },
    NotAFile(PathBuf),
    EmptyFile(PathBuf),
}

impl Display for SdxlSetupError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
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

impl StdError for SdxlSetupError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::MissingFile { source, .. } => Some(source),
            _ => None,
        }
    }
}
