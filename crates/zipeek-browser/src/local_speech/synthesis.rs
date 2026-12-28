use std::cell::RefCell;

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

thread_local! {
    static VOICE_PREFERENCES: RefCell<[Option<String>; 2]> = const { RefCell::new([None, None]) };
}

pub fn configure_voice_preferences(pronunciation: Option<String>, expressive: Option<String>) {
    VOICE_PREFERENCES.with(|preferences| *preferences.borrow_mut() = [pronunciation, expressive]);
}

pub fn voice_preference(expressive: bool) -> Option<String> {
    VOICE_PREFERENCES.with(|preferences| preferences.borrow()[usize::from(expressive)].clone())
}

fn valid_speaker(speaker: &str) -> bool {
    !speaker.is_empty()
        && speaker.len() <= 64
        && speaker
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

#[derive(Default)]
struct VoiceBag {
    pool: Vec<String>,
    remaining: Vec<String>,
    last: Option<String>,
}

impl VoiceBag {
    fn next(&mut self, pool: Vec<String>) -> Option<String> {
        if pool.is_empty() {
            return None;
        }
        if self.pool != pool || self.remaining.is_empty() {
            self.pool = pool;
            self.remaining = self.pool.clone();
            for i in (1..self.remaining.len()).rev() {
                let j = (js_sys::Math::random() * (i + 1) as f64) as usize;
                self.remaining.swap(i, j);
            }
        }
        let end = self.remaining.len() - 1;
        if self.remaining[end..].first() == self.last.as_ref() && end > 0 {
            self.remaining.swap(0, end);
        }
        let selected = self.remaining.pop();
        self.last = selected.clone();
        selected
    }
}

thread_local! {
    static VOICE_BAGS: RefCell<[VoiceBag; 2]> = RefCell::new(Default::default());
    static LAST_SPEAKER: RefCell<[Option<String>; 2]> = RefCell::new(Default::default());
}

pub fn last_selected_speaker(expressive: bool) -> Option<String> {
    LAST_SPEAKER.with(|state| state.borrow()[usize::from(expressive)].clone())
}

async fn resolve_speaker(preference: String, expressive: bool) -> Result<String, JsValue> {
    if !valid_speaker(&preference) {
        return Err(rejected("Invalid saved speaker key"));
    }
    if !preference.starts_with("random") {
        return Ok(preference);
    }
    let capabilities = super::service_capabilities().await?;
    let keys = capabilities
        .diagnostics
        .get("tts_supported_speaker_keys")
        .ok_or_else(|| rejected("Service does not advertise speakers"))?;
    let mask = match preference.as_str() {
        "random" => 3,
        "random_all" => 31,
        _ => preference
            .strip_prefix("random_")
            .and_then(|value| value.parse::<u8>().ok())
            .filter(|value| (1..=31).contains(value))
            .ok_or_else(|| rejected("Invalid random speaker pool"))?,
    };
    let pool = ["vivian", "serena", "uncle_fu", "dylan", "eric"]
        .into_iter()
        .enumerate()
        .filter(|(index, speaker)| {
            mask & (1_u8 << *index) != 0 && keys.split(',').any(|key| key == *speaker)
        })
        .map(|(_, speaker)| speaker.to_owned())
        .collect();
    VOICE_BAGS
        .with(|bags| bags.borrow_mut()[usize::from(expressive)].next(pool))
        .ok_or_else(|| rejected("No compatible random voices"))
}

async fn synthesize_profile(
    text: &str,
    limit: usize,
    expressive: bool,
    test: bool,
) -> Result<Blob, JsValue> {
    let base = match (expressive, test) {
        (false, false) => "/v1/tts",
        (false, true) => "/v1/tts/test",
        (true, false) => "/v1/tts/expressive",
        (true, true) => "/v1/tts/expressive/test",
    };
    synthesize_with_voice(text, limit, base, expressive).await
}

pub async fn regenerate_pronunciation(text: &str) -> Result<Blob, JsValue> {
    synthesize_with_voice(text, 4096, "/v1/tts/regenerate", false).await
}

async fn synthesize_with_voice(
    text: &str,
    limit: usize,
    base: &str,
    expressive: bool,
) -> Result<Blob, JsValue> {
    let path = match voice_preference(expressive) {
        Some(preference) => {
            let speaker = resolve_speaker(preference, expressive).await?;
            LAST_SPEAKER
                .with(|state| state.borrow_mut()[usize::from(expressive)] = Some(speaker.clone()));
            format!("{base}?speaker={speaker}")
        }
        None => {
            LAST_SPEAKER.with(|state| state.borrow_mut()[usize::from(expressive)] = None);
            base.to_owned()
        }
    };
    synthesize_path(text, limit, &path).await
}

pub async fn synthesize_expressive(text: &str) -> Result<Blob, JsValue> {
    synthesize_profile(text, 4096, true, false).await
}

pub async fn synthesize_expressive_test(text: &str) -> Result<Blob, JsValue> {
    synthesize_profile(text, 4096, true, true).await
}
