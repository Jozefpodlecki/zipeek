use super::require_image_backend;
use super::validate_api_url;

use gloo::timers::callback::Timeout;
use gloo::net::http::Request;
use gloo::net::http::Response;
use zipeek_services::image::ImageService;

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

pub(crate) async fn generate(
    image: &ImageService,
    api_url: &str,
    prompt: &str,
) -> Result<String, String> {
    if image.desktop_mode() {
        return image
            .generate(prompt)
            .await
            .map_err(|error| error.to_string());
    }
    require_image_backend(image, api_url).await?;
    let base = validate_api_url(api_url).map_err(str::to_owned)?;
    let response = Request::post(&format!("{base}/v1/images"))
        .json(&ImageGenerationRequest {
            prompt,
            width: 512,
            height: 512,
        })
        .map_err(|e| e.to_string())?
        .send()
        .await
        .map_err(|e| format!("Image server request failed: {e}"))?;
    if !response.ok() {
        return Err(service_failure(response).await);
    }
    let submitted: JobResponse = response.json().await.map_err(|e| e.to_string())?;
    if !is_uuid(&submitted.id) {
        return Err("Image server returned an invalid job identifier".into());
    }
    if !matches!(
        submitted.status.as_str(),
        "queued" | "running" | "completed"
    ) {
        return Err("Image server rejected the submitted image job".into());
    }
    for _ in 0..90 {
        let (sender, receiver) = futures::channel::oneshot::channel();
        let timer = Timeout::new(2000, move || {
            let _ = sender.send(());
        });
        let _ = receiver.await;
        drop(timer);
        let response = Request::get(&format!("{base}/v1/jobs/{}", submitted.id))
            .send()
            .await
            .map_err(|e| format!("Could not poll image job: {e}"))?;
        if !response.ok() {
            return Err(service_failure(response).await);
        }
        let job: JobResponse = response.json().await.map_err(|e| e.to_string())?;
        if job.id != submitted.id {
            return Err("Image server returned a different job".into());
        }
        match job.status.as_str() {
            "completed" => {
                let expected = format!("/v1/images/{}", submitted.id);
                if job.image_url.as_deref() != Some(expected.as_str()) {
                    return Err("Image server returned an unexpected image path".into());
                }
                return Ok(format!("{base}{expected}"));
            }
            "failed" => {
                return Err(job
                    .error
                    .map(|reason| {
                        reason
                            .chars()
                            .filter(|c| !c.is_control())
                            .take(300)
                            .collect::<String>()
                    })
                    .filter(|reason| !reason.trim().is_empty())
                    .unwrap_or_else(|| "Image generation failed".into()));
            }
            "queued" | "running" => (),
            _ => return Err("Image server returned an unknown job status".into()),
        }
    }
    Err("Image generation timed out; the server job may still be running".into())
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

async fn service_failure(response: Response) -> String {
    let status = response.status();
    match response.json::<ServiceErrorBody>().await {
        Ok(error) => match error.code.as_str() {
            "invalid_request" => "Image service rejected the prompt or dimensions".into(),
            "queue_full" => "Image generation queue is full".into(),
            "job_not_found" => "Image generation job was not found".into(),
            "image_not_found" => "Generated image was not found".into(),
            "storage_failure" => "Image storage is unavailable".into(),
            _ => format!("Image service returned HTTP {status}"),
        },
        Err(_) => format!("Image service returned HTTP {status}"),
    }
}

#[cfg(test)]
mod request_tests {
    use super::*;

    #[test]
    fn image_requests_use_named_serializable_fields() {
        let value = serde_json::to_value(ImageGenerationRequest {
            prompt: "A tree",
            width: 512,
            height: 512,
        })
        .unwrap();
        assert_eq!(
            value,
            serde_json::json!({
                "prompt": "A tree", "width": 512, "height": 512
            })
        );
    }
}
