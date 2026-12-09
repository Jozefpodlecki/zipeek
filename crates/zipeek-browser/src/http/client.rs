use super::{CachePolicy, HttpError, HttpStage, HttpUrl, RequestCancellation, ResponseLimit, body};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{RequestCache, RequestInit, Response, Window};

#[derive(Clone, Debug, PartialEq)]
pub struct BrowserHttpClient(Window);

impl BrowserHttpClient {
    pub fn new(window: Window) -> Self {
        Self(window)
    }

    pub async fn get_bytes(
        &self,
        url: &HttpUrl,
        cache: CachePolicy,
        limit: ResponseLimit,
        cancellation: &RequestCancellation,
    ) -> Result<Vec<u8>, HttpError> {
        cancellation.require_active()?;
        let options = RequestInit::new();
        options.set_method("GET");
        options.set_cache(match cache {
            CachePolicy::Browser => RequestCache::Default,
            CachePolicy::Revalidate => RequestCache::NoCache,
            CachePolicy::NoStore => RequestCache::NoStore,
        });
        options.set_signal(Some(&cancellation.signal()));
        let response = JsFuture::from(self.0.fetch_with_str_and_init(url.as_ref(), &options))
            .await
            .map_err(|error| cancellation.transport_error(HttpStage::Fetch, error))?
            .dyn_into::<Response>()
            .map_err(|_| HttpError::InvalidResponse)?;
        cancellation.require_active()?;
        if !response.ok() {
            let status = response.status();
            if let Some(stream) = response.body() {
                let _ = JsFuture::from(stream.cancel()).await;
            }
            return Err(HttpError::Status(status));
        }
        body::read(&response, limit, cancellation).await
    }

    pub async fn get_text(
        &self,
        url: &HttpUrl,
        cache: CachePolicy,
        limit: ResponseLimit,
        cancellation: &RequestCancellation,
    ) -> Result<String, HttpError> {
        let mut bytes = self.get_bytes(url, cache, limit, cancellation).await?;
        cancellation.require_active()?;
        if bytes.starts_with(&[0xef, 0xbb, 0xbf]) {
            bytes.drain(..3);
        }
        String::from_utf8(bytes).map_err(|error| HttpError::InvalidEncoding(error.utf8_error()))
    }
}
