use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Blob};

use super::operation::{rejected, require_available, speech_environment};

struct SynthesisRequest(AbortController);

impl Drop for SynthesisRequest {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(super) async fn synthesize(text: &str, limit: usize) -> Result<Blob, JsValue> {
    require_available()?;
    if text.trim().is_empty() || text.len() > limit || text.chars().any(char::is_control) {
        return Err(rejected("Invalid pronunciation text"));
    }
    let request = SynthesisRequest(AbortController::new()?);
    let response = speech_environment()?
        .http
        .fetch(
            "/v1/tts",
            "POST",
            Some("text/plain; charset=utf-8"),
            Some(&JsValue::from_str(text)),
            Some(&request.0),
        )
        .await?;
    let blob: Blob = JsFuture::from(response.blob()?).await?.dyn_into()?;
    if !(44.0..=8_000_000.0).contains(&blob.size()) {
        return Err(rejected("Invalid WAV response size"));
    }
    Ok(blob)
}

pub async fn synthesize_pronunciation(text: &str) -> Result<Blob, JsValue> {
    synthesize(text, 4096).await
}
