use std::collections::VecDeque;

use super::{DEFAULT_URL, ImageGenerationError, generate, generate_contextual, validate_api_url};
use crate::image::ImageService;

const CACHE_LIMIT: usize = 64;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularyImageRequest {
    pub entry_id: i32,
    pub sense_id: u32,
    pub prompt: String,
    pub representation_id: Option<String>,
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct CacheKey {
    endpoint: String,
    request: VocabularyImageRequest,
    renderer_identity: String,
    purpose: VocabularyImageAdmission,
}

impl CacheKey {
    fn new(
        image: &ImageService,
        endpoint: &str,
        request: &VocabularyImageRequest,
        renderer_identity: String,
        purpose: VocabularyImageAdmission,
    ) -> Result<Self, ImageGenerationError> {
        let endpoint = if image.desktop_mode() {
            DEFAULT_URL
        } else {
            validate_api_url(endpoint).map_err(ImageGenerationError::Endpoint)?
        };
        Ok(Self {
            endpoint: endpoint.to_owned(),
            request: request.clone(),
            renderer_identity,
            purpose,
        })
    }
}

#[derive(Default)]
pub(crate) struct VocabularyImageCache(VecDeque<(CacheKey, String)>);

impl VocabularyImageCache {
    pub(crate) fn get(&mut self, key: &CacheKey) -> Option<String> {
        let index = self.0.iter().position(|(candidate, _)| candidate == key)?;
        let entry = self.0.remove(index)?;
        let url = entry.1.clone();
        self.0.push_back(entry);
        Some(url)
    }

    pub(crate) fn insert(&mut self, key: CacheKey, url: String) {
        self.0.retain(|(candidate, _)| candidate != &key);
        if self.0.len() >= CACHE_LIMIT {
            self.0.pop_front();
        }
        self.0.push_back((key, url));
    }

    pub(crate) fn forget(&mut self, key: &CacheKey, url: &str) {
        self.0.retain(|(candidate, cached)| {
            candidate.endpoint != key.endpoint || candidate.request != key.request || cached != url
        });
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VocabularyImageAdmission {
    Optional,
    Essential,
}

pub async fn resolve_vocabulary(
    image: &ImageService,
    endpoint: &str,
    request: &VocabularyImageRequest,
    admission: VocabularyImageAdmission,
    refresh: bool,
) -> Result<Option<String>, ImageGenerationError> {
    let renderer = match super::renderer_identity(image, endpoint).await {
        Ok(identity) => identity,
        Err(_) if admission == VocabularyImageAdmission::Optional => return Ok(None),
        Err(error) => return Err(ImageGenerationError::Unavailable(error)),
    };
    let key = CacheKey::new(image, endpoint, request, renderer, admission)?;
    if !refresh {
        if let Some(url) = image.cached_vocabulary_image(&key) {
            return Ok(Some(url));
        }
    }
    let url = match admission {
        VocabularyImageAdmission::Optional => {
            generate_contextual(image, endpoint, &request.prompt).await?
        }
        VocabularyImageAdmission::Essential => {
            Some(generate(image, endpoint, &request.prompt).await?)
        }
    };
    if let Some(url) = &url {
        image.remember_vocabulary_image(key, url.clone());
    }
    Ok(url)
}

pub fn forget_vocabulary_image(
    image: &ImageService,
    endpoint: &str,
    request: &VocabularyImageRequest,
    url: &str,
) {
    if let Ok(key) = CacheKey::new(
        image,
        endpoint,
        request,
        String::new(),
        VocabularyImageAdmission::Essential,
    ) {
        image.forget_vocabulary_image(&key, url);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(sense_id: u32) -> CacheKey {
        CacheKey {
            endpoint: DEFAULT_URL.to_owned(),
            renderer_identity: "fixture-renderer".into(),
            purpose: VocabularyImageAdmission::Essential,
            request: VocabularyImageRequest {
                representation_id: None,
                entry_id: 1,
                sense_id,
                prompt: "apple".to_owned(),
            },
        }
    }

    #[test]
    fn cache_is_bounded_and_preserves_recent_entries() {
        let mut cache = VocabularyImageCache::default();
        for index in 0..CACHE_LIMIT as u32 {
            cache.insert(key(index), index.to_string());
        }
        assert_eq!(cache.get(&key(0)), Some("0".to_owned()));
        cache.insert(key(CACHE_LIMIT as u32), "new".to_owned());
        assert!(cache.get(&key(1)).is_none());
        assert_eq!(cache.0.len(), CACHE_LIMIT);
        assert_eq!(cache.get(&key(0)), Some("0".to_owned()));
    }

    #[test]
    fn old_decode_failure_cannot_remove_replacement() {
        let mut cache = VocabularyImageCache::default();
        cache.insert(key(1), "old".to_owned());
        cache.insert(key(1), "new".to_owned());
        cache.forget(&key(1), "old");
        assert_eq!(cache.get(&key(1)), Some("new".to_owned()));
        cache.forget(&key(1), "new");
        assert!(cache.get(&key(1)).is_none());
    }
}
