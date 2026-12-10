use super::{ImageGenerationError, require_image_backend, validate_api_url};
use futures::channel::oneshot;

use crate::image::ImageService;
use gloo::net::http::{Request, Response};
use gloo::timers::callback::Timeout;

use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
struct JobResponse {
    id: String,
    status: String,
    image_url: Option<String>,
    error: Option<String>,
}

#[derive(Serialize)]
struct ImageGenerationRequest<'a> {
    prompt: &'a str,
    width: u32,
    height: u32,
}

pub async fn generate(
    image: &ImageService,
    api_url: &str,
    prompt: &str,
) -> Result<String, ImageGenerationError> {
    if image.desktop_mode() {
        return image
            .generate(prompt)
            .await
            .map_err(ImageGenerationError::Native);
    }
    require_image_backend(image, api_url)
        .await
        .map_err(ImageGenerationError::Unavailable)?;
    let base = validate_api_url(api_url).map_err(ImageGenerationError::Endpoint)?;
    let response = Request::post(&format!("{base}/v1/images"))
        .json(&ImageGenerationRequest {
            prompt,
            width: 512,
            height: 512,
        })
        .map_err(ImageGenerationError::Payload)?
        .send()
        .await
        .map_err(ImageGenerationError::Submission)?;
    if !response.ok() {
        return Err(service_failure(response).await);
    }
    let submitted: JobResponse = response
        .json()
        .await
        .map_err(ImageGenerationError::Payload)?;
    if !is_uuid(&submitted.id) {
        return Err(ImageGenerationError::InvalidResponse(
            "Image server returned an invalid job identifier",
        ));
    }
    if !matches!(
        submitted.status.as_str(),
        "queued" | "running" | "completed"
    ) {
        return Err(ImageGenerationError::InvalidResponse(
            "Image server rejected the submitted image job",
        ));
    }
    for _ in 0..90 {
        let (sender, receiver) = oneshot::channel();
        let timer = Timeout::new(2000, move || {
            let _ = sender.send(());
        });
        let _ = receiver.await;
        drop(timer);
        let response = Request::get(&format!("{base}/v1/jobs/{}", submitted.id))
            .send()
            .await
            .map_err(ImageGenerationError::Poll)?;
        if !response.ok() {
            return Err(service_failure(response).await);
        }
        let job: JobResponse = response
            .json()
            .await
            .map_err(ImageGenerationError::Payload)?;
        if job.id != submitted.id {
            return Err(ImageGenerationError::InvalidResponse(
                "Image server returned a different job",
            ));
        }
        match job.status.as_str() {
            "completed" => {
                let expected = format!("/v1/images/{}", submitted.id);
                if job.image_url.as_deref() != Some(expected.as_str()) {
                    return Err(ImageGenerationError::InvalidResponse(
                        "Image server returned an unexpected image path",
                    ));
                }
                return Ok(format!("{base}{expected}"));
            }
            "failed" => {
                return Err(ImageGenerationError::JobFailed(
                    job.error
                        .map(|reason| {
                            reason
                                .chars()
                                .filter(|c| !c.is_control())
                                .take(300)
                                .collect::<String>()
                        })
                        .filter(|reason| !reason.trim().is_empty())
                        .unwrap_or_else(|| "Image generation failed".into()),
                ));
            }
            "queued" | "running" => (),
            _ => {
                return Err(ImageGenerationError::InvalidResponse(
                    "Image server returned an unknown job status",
                ));
            }
        }
    }
    Err(ImageGenerationError::TimedOut)
}

fn is_uuid(value: &str) -> bool {
    value.len() == 36
        && value.chars().enumerate().all(|(i, c)| {
            if [8, 13, 18, 23].contains(&i) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

#[derive(Deserialize)]
struct ServiceErrorBody {
    code: String,
}

async fn service_failure(response: Response) -> ImageGenerationError {
    let status = response.status();
    let message = match response.json::<ServiceErrorBody>().await {
        Ok(error) => match error.code.as_str() {
            "invalid_request" => "Image service rejected the prompt or dimensions".into(),
            "queue_full" => "Image generation queue is full".into(),
            "job_not_found" => "Image generation job was not found".into(),
            "image_not_found" => "Generated image was not found".into(),
            "storage_failure" => "Image storage is unavailable".into(),
            _ => format!("Image service returned HTTP {status}"),
        },
        Err(_) => format!("Image service returned HTTP {status}"),
    };
    ImageGenerationError::Rejected { status, message }
}
