use zipeek_image_server::protocol::JobStatus;
use zipeek_local_tls::IMAGE_PORT;

use serde::de::DeserializeOwned;
use std::{
    net::{Ipv4Addr, SocketAddr, SocketAddrV4},
    time::Duration,
};
use zipeek_image_server::protocol::*;
use zipeek_local_tls::service::*;

use super::error::ImageError;
use crate::services::native_http::{HttpRequest, HttpResponse, Method, Transport, request};

const ADDRESS: SocketAddr = SocketAddr::V4(SocketAddrV4::new(Ipv4Addr::LOCALHOST, IMAGE_PORT));
const MAX_BODY: usize = 128 * 1024;
const CONTROL_TIMEOUT: Duration = Duration::from_secs(10);

pub(super) struct ImageClient;

impl ImageClient {
    pub fn health(&self) -> Result<ServiceHealth, ImageError> {
        let health: ServiceHealth = self.request(Method::Get, "/health", &[], 200)?;
        if !health.is_ready_for(ServiceKind::Image) {
            return Err(ImageError::NotReady);
        }
        Ok(health)
    }

    pub fn submit(&self, request: &GenerateRequest) -> Result<ImageJob, ImageError> {
        let payload = serde_json::to_vec(request)
            .map_err(|_| ImageError::InvalidResponse("request encoding".into()))?;
        let job: ImageJob = self.request(Method::Post, "/v1/images", &payload, 202)?;
        if !matches!(
            job.status,
            JobStatus::Queued | JobStatus::Running | JobStatus::Completed
        ) {
            return Err(ImageError::InvalidResponse("submitted job status".into()));
        }
        Ok(job)
    }

    pub fn job(&self, submitted: &ImageJob) -> Result<ImageJob, ImageError> {
        let path = format!("/v1/jobs/{}", submitted.id);
        let job: ImageJob = self.request(Method::Get, &path, &[], 200)?;
        if job.id != submitted.id {
            return Err(ImageError::InvalidResponse(
                "job identifier mismatch".into(),
            ));
        }
        Ok(job)
    }

    fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        payload: &[u8],
        expected: u16,
    ) -> Result<T, ImageError> {
        if !matches!(
            (method, path),
            (Method::Get, "/health") | (Method::Post, "/v1/images")
        ) && !(method == Method::Get && valid_job_path(path))
        {
            return Err(ImageError::InvalidResponse(
                "unsupported image request path".into(),
            ));
        }
        let HttpResponse {
            status,
            body: bytes,
        } = request(
            Transport::ManagedTls,
            ADDRESS,
            HttpRequest {
                method,
                path,
                content_type: "application/json",
                payload,
                extra_headers: &[],
                max_body: MAX_BODY,
                timeout: CONTROL_TIMEOUT,
            },
        )
        .map_err(|error| ImageError::Transport(error.to_string()))?;
        if status != expected {
            return Err(ImageError::from_http(status, &bytes));
        }
        serde_json::from_slice(&bytes)
            .map_err(|_| ImageError::InvalidResponse("invalid JSON response".into()))
    }
}

fn valid_job_path(path: &str) -> bool {
    let Some(id) = path.strip_prefix("/v1/jobs/") else {
        return false;
    };
    id.len() == 36
        && id.chars().enumerate().all(|(index, ch)| {
            if [8, 13, 18, 23].contains(&index) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::valid_job_path;

    #[test]
    fn native_client_rejects_untrusted_paths() {
        assert!(valid_job_path(
            "/v1/jobs/01234567-89ab-cdef-0123-456789abcdef"
        ));
        assert!(!valid_job_path("/v1/jobs/../../etc/passwd"));
        assert!(!valid_job_path(
            "/v1/images/01234567-89ab-cdef-0123-456789abcdef"
        ));
    }
}
