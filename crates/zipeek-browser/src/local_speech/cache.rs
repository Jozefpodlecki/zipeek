use super::operation::{rejected, speech_environment};
use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use zipeek_tts_stt_client::cache_protocol::{
    CACHE_CONTENT_TYPE, CACHE_PATH, MAX_CACHE_STATUS_BYTES,
};
pub use zipeek_tts_stt_client::cache_protocol::{CacheAction, CacheFailure, CacheStatus};

pub async fn maintain_tts_cache(action: CacheAction) -> Result<CacheStatus, CacheFailure> {
    if !super::allowed() {
        return Err(CacheFailure::Disabled);
    }
    if let Err(error) = super::service_capabilities().await {
        web_sys::console::warn_1(&error);
        return Err(CacheFailure::Unavailable);
    }
    let bytes = Uint8Array::from(action.bytes());
    let result = async {
        let response = speech_environment()?
            .http
            .fetch(
                CACHE_PATH,
                "POST",
                Some(CACHE_CONTENT_TYPE),
                Some(&bytes.into()),
                None,
            )
            .await?;
        if let Some(failure) = CacheFailure::from_http(response.status()) {
            web_sys::console::warn_1(&JsValue::from_str(&format!(
                "TTS cache request returned HTTP {}",
                response.status()
            )));
            return Ok(Err(failure));
        }
        if response.headers().get("Content-Type")?.as_deref() != Some(CACHE_CONTENT_TYPE) {
            return Err(rejected("Unexpected TTS cache response type"));
        }
        let data = JsFuture::from(response.array_buffer()?)
            .await?
            .dyn_into::<ArrayBuffer>()?;
        if data.byte_length() as usize > MAX_CACHE_STATUS_BYTES {
            return Err(rejected("TTS cache response exceeds size limit"));
        }
        let status = CacheStatus::decode(&Uint8Array::new(&data).to_vec())
            .ok_or_else(|| rejected("Invalid TTS cache status"))?;
        Ok::<_, JsValue>(Ok(status))
    }
    .await;
    match result {
        Ok(status) => status,
        Err(error) => {
            web_sys::console::warn_1(&error);

            if super::service_capabilities().await.is_err() {
                Err(CacheFailure::Unavailable)
            } else {
                Err(CacheFailure::Failed)
            }
        }
    }
}
