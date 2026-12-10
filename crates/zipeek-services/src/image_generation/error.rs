use gloo::net::Error as TransportError;
use thiserror::Error;

use crate::ServiceError;

#[derive(Debug, Error)]
pub enum ImageGenerationError {
    #[error("{0}")]
    Endpoint(&'static str),
    #[error("{0}")]
    Unavailable(String),
    #[error(transparent)]
    Native(#[from] ServiceError),
    #[error("Image server request failed: {0}")]
    Submission(#[source] TransportError),
    #[error("Could not poll image job: {0}")]
    Poll(#[source] TransportError),
    #[error("{0}")]
    Payload(#[source] TransportError),
    #[error("{0}")]
    InvalidResponse(&'static str),
    #[error("{message}")]
    Rejected { status: u16, message: String },
    #[error("{0}")]
    JobFailed(String),
    #[error("Image generation timed out; the server job may still be running")]
    TimedOut,
}
