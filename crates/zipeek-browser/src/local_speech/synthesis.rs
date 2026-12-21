use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Blob};

use super::operation::*;

struct SynthesisRequest(AbortController);

impl Drop for SynthesisRequest {
    fn drop(&mut self) {
        self.0.abort();
    }
}

pub(super) async fn synthesize(text: &str, limit: usize) -> Result<Blob, JsValue> {
    synthesize_profile(text, limit, false, false).await
}

pub async fn synthesize_test(text: &str) -> Result<Blob, JsValue> {
    synthesize_profile(text, 4096, false, true).await
}

async fn synthesize_path(text: &str, limit: usize, path: &str) -> Result<Blob, JsValue> {
    require_available()?;
    if text.trim().is_empty() || text.len() > limit || text.chars().any(char::is_control) {
        return Err(rejected("Invalid pronunciation text"));
    }
    let request = SynthesisRequest(AbortController::new()?);
    let response = speech_environment()?
        .http
        .fetch(
            path,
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

fn voice_key(expressive: bool) -> &'static str {
    if expressive { "zipeek.speech.voice.expressive" } else { "zipeek.speech.voice.pronunciation" }
}

pub fn voice_preference(expressive: bool) -> Option<String> {
    web_sys::window()?.local_storage().ok()??.get_item(voice_key(expressive)).ok().flatten()
}

pub fn set_voice_preference(expressive: bool, speaker: &str) -> Result<(), JsValue> {
    if !speaker.is_empty() && !valid_speaker(speaker) { return Err(rejected("Invalid speaker key")); }
    let storage = web_sys::window().ok_or_else(|| rejected("Window unavailable"))?.local_storage()?.ok_or_else(|| rejected("Storage unavailable"))?;
    if speaker.is_empty() { storage.remove_item(voice_key(expressive)) } else { storage.set_item(voice_key(expressive), speaker) }
}

fn valid_speaker(speaker: &str) -> bool {
    !speaker.is_empty() && speaker.len() <= 64 && speaker.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

async fn synthesize_profile(text: &str, limit: usize, expressive: bool, test: bool) -> Result<Blob, JsValue> {
    let base = match (expressive, test) {
        (false, false) => "/v1/tts", (false, true) => "/v1/tts/test",
        (true, false) => "/v1/tts/expressive", (true, true) => "/v1/tts/expressive/test",
    };
    let path = match voice_preference(expressive) {
        Some(speaker) if valid_speaker(&speaker) => format!("{base}?speaker={speaker}"),
        Some(_) => return Err(rejected("Invalid saved speaker key")),
        None => base.to_owned(),
    };
    synthesize_path(text, limit, &path).await
}

pub async fn synthesize_expressive(text: &str) -> Result<Blob, JsValue> {
    synthesize_profile(text, 4096, true, false).await
}

pub async fn synthesize_expressive_test(text: &str) -> Result<Blob, JsValue> {
    synthesize_profile(text, 4096, true, true).await
}
