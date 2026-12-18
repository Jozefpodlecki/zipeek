use std::{thread, time::Duration};
use zipeek_image_server::protocol::JobStatus;

use super::{
    client::ImageClient,
    error::ImageError,
    model::{StoredImage, generation_request},
};

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const MAX_POLLS: usize = 90;

pub fn generate(prompt: &str) -> Result<StoredImage, ImageError> {
    let request = generation_request(prompt)?;
    let client = ImageClient;
    let health = client.health()?;
    require_inference_backend(&health.backend)?;
    let submitted = client.submit(&request)?;
    for attempt in 0..=MAX_POLLS {
        let job = client.job(&submitted)?;
        match job.status {
            JobStatus::Completed => return StoredImage::from_job(&job),
            JobStatus::Failed => {
                let reason = job.error.unwrap_or_default();
                let reason: String = reason
                    .chars()
                    .filter(|ch| !ch.is_control())
                    .take(300)
                    .collect();
                return Err(ImageError::GenerationFailed(if reason.trim().is_empty() {
                    "Unknown backend failure".into()
                } else {
                    reason
                }));
            }
            JobStatus::Queued | JobStatus::Running if attempt < MAX_POLLS => {
                thread::sleep(POLL_INTERVAL);
            }
            JobStatus::Queued | JobStatus::Running => break,
        }
    }
    Err(ImageError::Timeout)
}

pub fn health() -> Result<zipeek_local_tls::service::ServiceHealth, ImageError> {
    ImageClient.health()
}

fn require_inference_backend(backend: &str) -> Result<(), ImageError> {
    match backend {
        "sdxl" => Ok(()),
        "placeholder" => Err(ImageError::PreviewOnly),
        other => Err(ImageError::UnsupportedBackend(other.to_owned())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_backend_is_never_treated_as_generation() {
        assert!(require_inference_backend("sdxl").is_ok());
        assert!(matches!(
            require_inference_backend("placeholder"),
            Err(ImageError::PreviewOnly)
        ));
        assert!(require_inference_backend("other").is_err());
    }
}
