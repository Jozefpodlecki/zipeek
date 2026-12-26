use super::operation::*;
use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use zipeek_tts_stt_client::cache_protocol::*;
pub use zipeek_tts_stt_client::cache_protocol::{
    CACHE_PAGE_SIZE, CacheAction, CacheEntry, CacheFailure, CachePage, CachePageRequest,
    CacheStatus, PersistenceState,
};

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

pub async fn cache_page(request: CachePageRequest) -> Result<CachePage, JsValue> {
    require_available()?;
    let bytes =
        postcard::to_allocvec(&request).map_err(|_| rejected("Invalid cache page request"))?;
    let bytes = Uint8Array::from(bytes.as_slice());
    let response = speech_environment()?
        .http
        .fetch(
            CACHE_PAGE_PATH,
            "POST",
            Some(CACHE_CONTENT_TYPE),
            Some(&bytes.into()),
            None,
        )
        .await?;
    if !response.ok()
        || response.headers().get("Content-Type")?.as_deref() != Some(CACHE_CONTENT_TYPE)
    {
        return Err(rejected("Could not load cached recordings"));
    }
    let data = JsFuture::from(response.array_buffer()?)
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if data.byte_length() as usize > MAX_CACHE_STATUS_BYTES {
        return Err(rejected("Cache page response exceeds size limit"));
    }
    CachePage::decode(&Uint8Array::new(&data).to_vec())
        .ok_or_else(|| rejected("Invalid cache page response"))
}

pub async fn cached_audio(digest: &str) -> Result<Vec<u8>, JsValue> {
    if !super::allowed() || !valid_cache_digest(digest.as_bytes()) {
        return Err(rejected("Invalid cached audio request"));
    }
    let bytes = Uint8Array::from(digest.as_bytes());
    let response = speech_environment()?
        .http
        .fetch(
            CACHE_AUDIO_PATH,
            "POST",
            Some(CACHE_CONTENT_TYPE),
            Some(&bytes.into()),
            None,
        )
        .await?;
    if !response.ok() || response.headers().get("Content-Type")?.as_deref() != Some("audio/wav") {
        return Err(rejected("Cached recording unavailable; refresh the cache"));
    }
    let data = JsFuture::from(response.array_buffer()?)
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if data.byte_length() < 44 || data.byte_length() as usize > MAX_CACHE_AUDIO_BYTES {
        return Err(rejected("Invalid cached audio size"));
    }
    let wav = Uint8Array::new(&data).to_vec();
    if &wav[..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Err(rejected("Invalid cached WAV"));
    }
    Ok(wav)
}

pub fn download_cached_audio(digest: &str, wav: &[u8]) -> Result<(), JsValue> {
    if !valid_cache_digest(digest.as_bytes()) {
        return Err(rejected("Invalid cache identity"));
    }
    super::download_wav(wav, &format!("zipeek-tts-{digest}.wav"))
}
