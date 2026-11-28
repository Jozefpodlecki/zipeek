use serde::{Deserialize, Serialize};

pub use crate::jobs::{ImageJob, JobStatus};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenerateRequest {
    pub prompt: String,
    pub width: u32,
    pub height: u32,
}

impl GenerateRequest {
    pub fn validate(&self) -> bool {
        !self.prompt.trim().is_empty()
            && self.prompt.chars().count() <= 500
            && matches!(self.width, 256 | 512 | 768)
            && matches!(self.height, 256 | 512 | 768)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImageHealth {
    pub status: String,
    pub backend: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageErrorCode {
    InvalidRequest,
    QueueFull,
    JobNotFound,
    ImageNotFound,
    StorageFailure,
    InvalidMetadata,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImageErrorResponse {
    pub code: ImageErrorCode,
    pub error: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_generation_dimensions_and_prompt() {
        let request = GenerateRequest {
            prompt: "A cat sits next to a dog".into(),
            width: 512,
            height: 512,
        };
        assert!(request.validate());
        assert!(
            !GenerateRequest {
                width: 300,
                ..request.clone()
            }
            .validate()
        );
        assert!(
            !GenerateRequest {
                prompt: " ".into(),
                ..request.clone()
            }
            .validate()
        );
        assert!(
            !GenerateRequest {
                prompt: "a".repeat(501),
                ..request
            }
            .validate()
        );
    }

    #[test]
    fn error_contract_retains_message_and_code() {
        let error = ImageErrorResponse {
            code: ImageErrorCode::QueueFull,
            error: "image job queue is full".into(),
        };
        let value = serde_json::to_value(&error).unwrap();
        assert_eq!(value["code"], "queue_full");
        assert_eq!(value["error"], "image job queue is full");
        assert_eq!(
            serde_json::from_value::<ImageErrorResponse>(value)
                .unwrap()
                .code,
            ImageErrorCode::QueueFull
        );
    }
}
