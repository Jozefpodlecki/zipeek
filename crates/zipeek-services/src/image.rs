#[cfg(feature = "image-generation")]
use crate::image_generation::CacheKey;
use web_sys::Url;
#[cfg(feature = "image-generation")]
use zipeek_application::operations::RequestTicket;
use zipeek_local_tls::IMAGE_URL;

use crate::{AppServices, ServiceError, tauri::commands};

#[derive(Clone, Debug, PartialEq)]
pub struct ImageService(pub(crate) AppServices);

impl ImageService {
    pub fn desktop_mode(&self) -> bool {
        self.0.runtime().supports_managed_services()
    }

    #[cfg(feature = "image-generation")]
    pub(super) fn try_contextual_image(&self) -> Option<RequestTicket> {
        self.0.contextual_image_scope.try_begin()
    }

    #[cfg(feature = "image-generation")]
    pub(super) fn cached_vocabulary_image(&self, key: &CacheKey) -> Option<String> {
        self.0.vocabulary_images.borrow_mut().get(key)
    }

    #[cfg(feature = "image-generation")]
    pub(super) fn remember_vocabulary_image(&self, key: CacheKey, url: String) {
        self.0.vocabulary_images.borrow_mut().insert(key, url);
    }

    #[cfg(feature = "image-generation")]
    pub(super) fn forget_vocabulary_image(&self, key: &CacheKey, url: &str) {
        self.0.vocabulary_images.borrow_mut().forget(key, url);
    }

    pub async fn health(&self) -> Result<String, ServiceError> {
        Ok(self.health_profile().await?.backend)
    }

    pub async fn health_profile(
        &self,
    ) -> Result<zipeek_local_tls::service::ServiceHealth, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .execute::<commands::ImageHealth>(&serde_json::json!({}))
            .await?)
    }

    pub async fn generate(&self, prompt: &str) -> Result<String, ServiceError> {
        let response = self
            .0
            .desktop_native()?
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
    Ok(format!("{IMAGE_URL}/v1/images/{id}"))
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
            "https://localhost:1431/v1/images/01234567-89ab-cdef-0123-456789abcdef"
        );
        assert!(stored_image_url("../../../secret").is_err());
    }
}
