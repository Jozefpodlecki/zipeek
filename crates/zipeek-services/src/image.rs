use web_sys::Url;

use crate::{AppServices, RuntimeKind, ServiceError, tauri::commands};

#[derive(Clone)]
pub struct ImageService(pub(crate) AppServices);

impl ImageService {
    pub fn desktop_mode(&self) -> bool {
        self.0.runtime() == RuntimeKind::Desktop
    }

    pub async fn health(&self) -> Result<String, ServiceError> {
        Ok(self
            .0
            .native()?
            .execute::<commands::ImageHealth>(&serde_json::json!({}))
            .await?)
    }

    pub async fn generate(&self, prompt: &str) -> Result<String, ServiceError> {
        let response = self
            .0
            .native()?
            .execute::<commands::ImageGenerate>(&serde_json::json!({ "prompt": prompt }))
            .await?;
        let identifier = response
            .as_str()
            .ok_or(ServiceError::InvalidResponse("image generation"))?;
        stored_image_url(identifier)
    }
}

fn stored_image_url(id: &str) -> Result<String, ServiceError> {
    if id.len() != 36
        || !id.chars().enumerate().all(|(index, ch)| {
            if [8, 13, 18, 23].contains(&index) {
                ch == '-'
            } else {
                ch.is_ascii_hexdigit()
            }
        })
    {
        return Err(ServiceError::InvalidImageId);
    }
    Ok(format!("http://127.0.0.1:1431/v1/images/{id}"))
}

pub fn release_blob_url(url: &str) {
    if url.starts_with("blob:") {
        let _ = Url::revoke_object_url(url);
    }
}

#[cfg(test)]
mod tests {
    use super::stored_image_url;

    #[test]
    fn accepts_only_persistent_uuid_image_urls() {
        assert_eq!(
            stored_image_url("01234567-89ab-cdef-0123-456789abcdef").unwrap(),
            "http://127.0.0.1:1431/v1/images/01234567-89ab-cdef-0123-456789abcdef"
        );
        assert!(stored_image_url("../../../secret").is_err());
    }
}
