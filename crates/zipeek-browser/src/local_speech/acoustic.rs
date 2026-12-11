//! Trusted local acoustic requests use the same recorded-audio operation lease
//! and decoder as transcription; no browser-specific acoustic scoring.
use js_sys::{ArrayBuffer, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Blob};
use zipeek_tts_stt_client::acoustic_protocol::{
    AcousticMeasurements, ANALYSIS_CONTENT_TYPE, ANALYSIS_PATH, MAX_ANALYSIS_BYTES,
};

use super::{
    browser_api::decode_audio, error::SpeechError, lifecycle::OperationGuard,
    operation::{OperationKind, SpeechGeneration, active, begin, rejected, speech_environment},
    recording_pcm,
};

pub async fn analyze_recording(url: &str) -> Result<AcousticMeasurements, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    let wav = recording_pcm(url).await?;
    send_analysis(&wav, generation, &abort).await
}

/// A single continuous reference clip. Separate syllable recordings are not
/// combined into a fictitious connected-speech reference.
pub async fn analyze_reference_clip(clip: &Blob) -> Result<AcousticMeasurements, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    if !(1.0..=8_000_000.0).contains(&clip.size()) {
        return Err(rejected("Reference audio exceeds the analysis size limit"));
    }
    let data = JsFuture::from(clip.array_buffer()).await?.dyn_into::<ArrayBuffer>()?;
    let wav = decode_audio(data).await?;
    send_analysis(&wav, generation, &abort).await
}

async fn send_analysis(
    wav: &[u8],
    generation: SpeechGeneration,
    abort: &AbortController,
) -> Result<AcousticMeasurements, JsValue> {
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    let bytes = Uint8Array::from(wav);
    let response = speech_environment()?.http.fetch(
        ANALYSIS_PATH, "POST", Some("audio/wav"), Some(&bytes.into()), Some(abort),
    ).await?;
    let content_type = response.headers().get("Content-Type")?;
    if content_type.as_deref() != Some(ANALYSIS_CONTENT_TYPE) {
        return Err(rejected("Unexpected acoustic response type"));
    }
    let data = JsFuture::from(response.array_buffer()?).await?.dyn_into::<ArrayBuffer>()?;
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if data.byte_length() as usize > MAX_ANALYSIS_BYTES {
        return Err(rejected("Acoustic response exceeds the size limit"));
    }
    AcousticMeasurements::decode(&Uint8Array::new(&data).to_vec())
        .ok_or_else(|| rejected("Invalid acoustic response"))
}
