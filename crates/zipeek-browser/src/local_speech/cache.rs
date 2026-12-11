use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use zipeek_tts_stt_client::cache_protocol::{CACHE_CONTENT_TYPE, CACHE_PATH, MAX_CACHE_STATUS_BYTES};
pub use zipeek_tts_stt_client::cache_protocol::{CacheAction, CacheStatus};
use super::operation::{rejected, require_available, speech_environment};

pub async fn maintain_tts_cache(action: CacheAction) -> Result<CacheStatus, JsValue> {
    require_available()?;
    let bytes = Uint8Array::from(action.bytes());
    let response = speech_environment()?.http.fetch(
        CACHE_PATH, "POST", Some(CACHE_CONTENT_TYPE), Some(&bytes.into()), None,
    ).await?;
    if response.headers().get("Content-Type")?.as_deref() != Some(CACHE_CONTENT_TYPE) {
        return Err(rejected("Unexpected TTS cache response type"));
    }
    let data = JsFuture::from(response.array_buffer()?).await?.dyn_into::<ArrayBuffer>()?;
    if data.byte_length() as usize > MAX_CACHE_STATUS_BYTES {
        return Err(rejected("TTS cache response exceeds size limit"));
    }
    CacheStatus::decode(&Uint8Array::new(&data).to_vec()).ok_or_else(|| rejected("Invalid TTS cache status"))
}
