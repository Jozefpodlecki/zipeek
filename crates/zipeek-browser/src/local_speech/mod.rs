mod acoustic;
mod assessment;
pub use assessment::{AssessmentResult, SyllableComparison, UnavailableReason, assess_recording};
mod browser_api;
mod cache;
mod capture;
mod error;
mod lifecycle;
pub mod live;
mod media;
mod operation;
mod playback;
mod prepared;
mod synthesis;
mod vad;

pub use acoustic::{analyze_recording, analyze_reference_clip};
pub use cache::{
    CACHE_PAGE_SIZE, CacheAction, CacheEntry, CacheFailure, CachePage, CachePageRequest,
    CacheStatus, PersistenceState, cache_page, cached_audio, download_cached_audio,
    maintain_tts_cache,
};
pub use capture::{
    AutoStopMode, microphone_auto_stop_tick, microphone_level, microphone_processing,
    microphone_recording, microphone_waveform,
};
pub use operation::{allowed, cancel, configure_origin, finish_microphone_recording};
pub use playback::{
    SpeechPlayback, SpeechPlaybackStatus, play_matching_audio, play_prepared_reference,
    play_recorded_wav,
};
pub use prepared::{PreparedSpeechAudio, prepare_matching_audio, prepare_record_reference_audio};
pub use synthesis::{
    configure_voice_preferences, last_selected_speaker, regenerate_pronunciation,
    synthesize_expressive, synthesize_expressive_test, synthesize_pronunciation, synthesize_test,
    voice_preference,
};
pub use zipeek_tts_stt_client::SpeechCapabilities as LocalSpeechCapabilities;
pub use zipeek_tts_stt_client::acoustic_protocol::{AcousticMeasurements, PitchFrame};

use js_sys::{ArrayBuffer, Uint8Array, global};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, Url};

use crate::audio::WaveformPeaks;
use browser_api::{assign, decode_audio, invoke, property};
use capture::capture;
use error::SpeechError;
use lifecycle::OperationGuard;
use media::wav_blob;
use operation::{
    OperationKind, SpeechGeneration, active, begin, rejected, require_available, revoke,
    speech_environment,
};

pub fn recorded_wav_waveform(wav: &[u8]) -> Vec<f32> {
    if wav.len() < 44 || &wav[..4] != b"RIFF" || &wav[8..12] != b"WAVE" {
        return Vec::new();
    }
    let Some(offset) = wav.windows(4).position(|bytes| bytes == b"data") else {
        return Vec::new();
    };
    if offset + 8 > wav.len() {
        return Vec::new();
    }
    let declared =
        u32::from_le_bytes(wav[offset + 4..offset + 8].try_into().unwrap_or([0; 4])) as usize;
    let end = (offset + 8).saturating_add(declared).min(wav.len());
    if end <= offset + 8 || end - offset - 8 > 8_000_000 {
        return Vec::new();
    }
    let pcm: Vec<f32> = wav[offset + 8..end]
        .chunks_exact(2)
        .map(|bytes| i16::from_le_bytes([bytes[0], bytes[1]]) as f32 / 32768.0)
        .collect();
    WaveformPeaks::from_samples(&pcm, 32).as_slice().to_vec()
}

pub async fn service_capabilities() -> Result<LocalSpeechCapabilities, JsValue> {
    require_available()?;
    let response = speech_environment()?
        .http
        .fetch("/v1/capabilities", "GET", None, None, None)
        .await?;
    let body = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .unwrap_or_default();
    LocalSpeechCapabilities::parse(&body).map_err(|error| rejected(&error.to_string()))
}

pub async fn capabilities() -> Result<String, JsValue> {
    let state = service_capabilities().await?;
    Ok(format!(
        "Local service: voice {}, microphone {}",
        if state.synthesis {
            "available"
        } else {
            "unavailable"
        },
        if state.recognition {
            "available"
        } else {
            "unavailable"
        },
    ))
}

pub fn download_recorded_wav(wav: &[u8]) -> Result<(), JsValue> {
    download_wav(wav, "zipeek-recording.wav")
}

fn download_wav(wav: &[u8], filename: &str) -> Result<(), JsValue> {
    if !allowed()
        || wav.len() < 44
        || wav.len() > 8_000_000
        || &wav[..4] != b"RIFF"
        || &wav[8..12] != b"WAVE"
    {
        return Err(rejected("No valid local WAV to download"));
    }
    let blob = wav_blob(wav)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let result = (|| {
        let document = property(&global(), "document")?;
        let anchor = invoke(&document, "createElement", &[JsValue::from_str("a")])?;
        assign(&anchor, "href", &JsValue::from_str(&url))?;
        assign(&anchor, "download", &JsValue::from_str(filename))?;
        let body = property(&document, "body")?;
        invoke(&body, "appendChild", &[anchor.clone()])?;
        let clicked = invoke(&anchor, "click", &[]);
        let _ = invoke(&body, "removeChild", &[anchor]);
        clicked?;
        Ok::<(), JsValue>(())
    })();
    if result.is_ok() {
        let cleanup_url = url.clone();
        let cleanup = Closure::once_into_js(move || revoke(&cleanup_url));
        if invoke(
            &global(),
            "setTimeout",
            &[cleanup, JsValue::from_f64(1000.0)],
        )
        .is_err()
        {
            revoke(&url);
        }
    } else {
        revoke(&url);
    }
    result
}

pub struct RecordedTranscription {
    pub wav: Vec<u8>,
    pub transcript: Result<String, JsValue>,
}

pub async fn transcribe_microphone_with_audio() -> Result<RecordedTranscription, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    async {
        let wav = capture(generation, 5_000, None).await?;
        let transcript = send_audio(&wav, generation, &abort).await;
        Ok(RecordedTranscription { wav, transcript })
    }
    .await
}

pub async fn transcribe_microphone_with_auto_stop(
    mode: AutoStopMode,
) -> Result<RecordedTranscription, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    let (maximum_ms, detector) = mode.settings();
    async {
        let wav = capture(generation, maximum_ms, Some(detector)).await?;
        let transcript = send_audio(&wav, generation, &abort).await;
        Ok(RecordedTranscription { wav, transcript })
    }
    .await
}

async fn send_audio(
    wav: &[u8],
    generation: SpeechGeneration,
    abort: &AbortController,
) -> Result<String, JsValue> {
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    let bytes = Uint8Array::from(wav);
    let response = speech_environment()?
        .http
        .fetch(
            "/v1/stt",
            "POST",
            Some("audio/wav"),
            Some(&bytes.into()),
            Some(abort),
        )
        .await?;
    let transcript = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .unwrap_or_default()
        .trim()
        .to_owned();
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if transcript.is_empty() {
        return Err(rejected("No Mandarin speech detected"));
    }
    Ok(transcript)
}

async fn recording_pcm(url: &str) -> Result<Vec<u8>, JsValue> {
    if !url.starts_with("blob:") {
        return Err(rejected(
            "Only an in-memory browser recording may be processed",
        ));
    }
    let response = speech_environment()?.http.object_url_response(url).await?;
    let data = JsFuture::from(response.array_buffer()?)
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if data.byte_length() == 0 || data.byte_length() > 8_000_000 {
        return Err(rejected("Recording exceeds local speech size limit"));
    }
    decode_audio(data).await
}

pub async fn transcribe_recording(url: &str) -> Result<String, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let _operation = OperationGuard::new(generation);
    let wav = recording_pcm(url).await?;
    send_audio(&wav, generation, &abort).await
}

pub async fn transcribe_microphone() -> Result<String, JsValue> {
    transcribe_microphone_with_audio().await?.transcript
}
