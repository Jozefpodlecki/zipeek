use serde::Serialize;
use zipeek_image_server::protocol::{GenerateRequest, ImageJob, JobStatus};

use super::error::ImageError;

pub(super) const IMAGE_WIDTH: u32 = 512;
pub(super) const IMAGE_HEIGHT: u32 = 512;

#[derive(Serialize)]
pub struct StoredImage(String);

impl StoredImage {
    pub(super) fn from_job(job: &ImageJob) -> Result<Self, ImageError> {
        if !matches!(job.status, JobStatus::Completed) {
            return Err(ImageError::InvalidResponse("job is not complete".into()));
        }
        let id = job.id.to_string();
        let expected = format!("/v1/images/{id}");
        if job.image_url.as_deref() != Some(expected.as_str()) {
            return Err(ImageError::InvalidResponse("unexpected image path".into()));
        }
        Ok(Self(id))
    }

    pub(super) fn id(&self) -> &str {
        &self.0
    }
}

pub(super) fn generation_request(prompt: &str) -> Result<GenerateRequest, ImageError> {
    let request = GenerateRequest {
        prompt: prompt.to_owned(),
        width: IMAGE_WIDTH,
        height: IMAGE_HEIGHT,
    };
    if !request.validate() {
        return Err(ImageError::InvalidPrompt);
    }
    Ok(request)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_generation_request_is_typed_and_validated() {
        let request = generation_request("A landscape scene").unwrap();
        assert_eq!(request.width, 512);
        assert_eq!(request.height, 512);
        assert_eq!(
            serde_json::to_value(request).unwrap()["prompt"],
            "A landscape scene"
        );
        assert!(generation_request("   ").is_err());
    }
}
