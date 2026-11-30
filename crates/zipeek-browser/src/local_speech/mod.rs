mod browser_api;
mod error;
pub mod live;
mod media;
mod vad;

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use js_sys::{global, Date, Array, ArrayBuffer, Function, Promise, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use wasm_bindgen_futures::JsFuture;

use browser_api::{assign, decode_audio, invoke, property};
use error::SpeechError;
use media::{AudioDecoder, ObjectUrl, stop_tracks, wav_blob};
use vad::{SpeechStopDetector, VadConfig};
use web_sys::{
    Window, Navigator,
    AbortController, AnalyserNode, AudioContext, Blob, HtmlAudioElement, MediaRecorder,
    MediaStream, MediaStreamAudioSourceNode, MediaStreamConstraints, BlobEvent, BlobPropertyBag, Url,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct SpeechGeneration(u64);

impl SpeechGeneration {
    fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum OperationKind {
    #[default]
    Idle,
    Playback,
    Recording,
}

#[derive(Default)]
struct PlaybackState {
    audio: Option<HtmlAudioElement>,
    audio_url: Option<String>,
}

#[derive(Default)]
struct CaptureState {
    microphone: Option<MediaStream>,
    audio_context: Option<AudioContext>,
    analyser: Option<AnalyserNode>,
    audio_source: Option<MediaStreamAudioSourceNode>,
    recording_stop: Option<Function>,
    finishing: bool,
    vad: Option<SpeechStopDetector>,
}

#[derive(Default)]
struct LocalState {
    environment: Option<SpeechEnvironment>,
    enabled: bool,
    trusted_origin: bool,
    generation: SpeechGeneration,
    operation: OperationKind,
    abort: Option<AbortController>,
    playback: PlaybackState,
    capture: CaptureState,
}

thread_local! {
    static LOCAL: RefCell<LocalState> = RefCell::new(LocalState::default());
}

fn rejected(message: &str) -> JsValue {
    JsValue::from_str(message)
}

fn valid_origin(origin: &str) -> bool {
    matches!(
        origin,
        "http://localhost:1420" | "http://localhost.:1420" | "http://127.0.0.1:1420"
    )
}

#[derive(Clone)]
struct SpeechEnvironment {
    window: Window,
    navigator: Navigator,
    http: browser_api::SpeechHttp,
}

fn speech_environment() -> Result<SpeechEnvironment, JsValue> {
    LOCAL
        .with(|state| state.borrow().environment.clone())
        .ok_or_else(|| SpeechError::BrowserUnavailable.into())
}

pub fn configure_origin(window: &Window, origin: &str) {
    let trusted = valid_origin(origin) || browser_api::tauri_available();
    if !trusted {
        cancel();
    }
    LOCAL.with(|state| {
        let mut state = state.borrow_mut();
        state.environment = Some(SpeechEnvironment {
            window: window.clone(),
            navigator: window.navigator(),
            http: browser_api::SpeechHttp::new(window.clone()),
        });
        state.trusted_origin = trusted;
        if !trusted {
            state.enabled = false;
        }
    });
}

pub fn allowed() -> bool {
    LOCAL.with(|state| state.borrow().trusted_origin)
}

pub fn enabled() -> bool {
    allowed() && LOCAL.with(|state| state.borrow().enabled)
}

fn require_enabled() -> Result<(), JsValue> {
    if enabled() {
        Ok(())
    } else {
        Err(rejected(
            "Enable local speech explicitly in Speech settings first",
        ))
    }
}

fn revoke(url: &str) {
    let _ = Url::revoke_object_url(url);
}

pub fn cancel() {
    let (abort, audio, url, microphone, context, stop) = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation = state.generation.next();
        state.operation = OperationKind::Idle;
        state.capture.finishing = false;
        state.capture.vad = None;
        (
            state.abort.take(),
            state.playback.audio.take(),
            state.playback.audio_url.take(),
            state.capture.microphone.take(),
            state.capture.audio_context.take(),
            state.capture.recording_stop.take(),
        )
    });
    LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        state.capture.analyser = None;
        state.capture.audio_source = None;
    });
    if let Some(stop) = stop {
        let _ = stop.call0(&JsValue::NULL);
    }
    if let Some(context) = context {
        let _ = context.close();
    }
    if let Some(abort) = abort {
        abort.abort();
    }
    if let Some(audio) = audio {
        let _ = audio.pause();
        let _ = audio.remove_attribute("src");
        audio.load();
    }
    if let Some(url) = url {
        revoke(&url);
    }
    if let Some(microphone) = microphone {
        stop_tracks(&microphone);
    }
}

pub fn finish_microphone_recording() -> bool {
    let resolver = LOCAL.with(|cell| cell.borrow_mut().capture.recording_stop.take());
    if let Some(resolver) = resolver {
        let _ = resolver.call0(&JsValue::NULL);
        true
    } else {
        false
    }
}

pub fn playback_progress() -> Option<f64> {
    let audio = LOCAL.with(|cell| cell.borrow().playback.audio.clone())?;
    let duration = audio.duration();
    let current = audio.current_time();
    if !duration.is_finite() || duration <= 0.0 || !current.is_finite() {
        return None;
    }
    Some((current / duration).clamp(0.0, 1.0))
}

pub fn seek_playback(fraction: f64) -> bool {
    if !fraction.is_finite() {
        return false;
    }
    let Some(audio) = LOCAL.with(|cell| cell.borrow().playback.audio.clone()) else {
        return false;
    };
    let duration = audio.duration();
    if !duration.is_finite() || duration <= 0.0 {
        return false;
    }
    audio.set_current_time(fraction.clamp(0.0, 1.0) * duration);
    true
}

pub fn microphone_auto_stop_tick() -> bool {
    let analyser = LOCAL.with(|cell| {
        let state = cell.borrow();
        if state.operation != OperationKind::Recording
            || state.capture.recording_stop.is_none()
            || state.capture.finishing
            || state.capture.vad.is_none()
        {
            return None;
        }
        state.capture.analyser.clone()
    });
    let Some(analyser) = analyser else {
        return false;
    };
    let mut samples = vec![0.0_f32; 512];
    analyser.get_float_time_domain_data(&mut samples);
    let now_ms = property(&global(), "performance")
        .ok()
        .and_then(|clock| invoke(&clock, "now", &[]).ok())
        .and_then(|time| time.as_f64())
        .unwrap_or_else(Date::now);
    let should_stop = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        state
            .capture
            .vad
            .as_mut()
            .is_some_and(|vad| vad.observe(&samples, now_ms))
    });
    should_stop && finish_microphone_recording()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AutoStopMode {
    HskWord,
    CustomSentence,
}

impl AutoStopMode {
    fn settings(self) -> (i32, VadConfig) {
        match self {
            Self::HskWord => (9_000, VadConfig { silence_ms: 900.0 }),
            Self::CustomSentence => (
                28_000,
                VadConfig {
                    silence_ms: 1_500.0,
                },
            ),
        }
    }
}

pub fn microphone_processing() -> bool {
    LOCAL.with(|cell| cell.borrow().capture.finishing)
}

pub fn microphone_level() -> Option<f32> {
    let analyser = LOCAL.with(|cell| cell.borrow().capture.analyser.clone())?;
    let mut samples = vec![0.0_f32; 256];
    analyser.get_float_time_domain_data(&mut samples);
    let rms = (samples.iter().map(|v| v * v).sum::<f32>() / samples.len() as f32).sqrt();
    Some((rms * 5.0).clamp(0.0, 1.0))
}

pub fn microphone_waveform() -> Option<Vec<f32>> {
    let analyser = LOCAL.with(|cell| cell.borrow().capture.analyser.clone())?;
    let mut samples = vec![0.0_f32; 512];
    analyser.get_float_time_domain_data(&mut samples);
    Some(microphone_rms_peaks(&samples, 32))
}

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
    waveform_peaks(&pcm, 32)
}

fn release_audio_meter(generation: SpeechGeneration) {
    let context = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return None;
        }
        state.capture.recording_stop = None;
        state.capture.vad = None;
        state.capture.finishing = true;
        state.capture.analyser = None;
        state.capture.audio_source = None;
        state.capture.audio_context.take()
    });
    if let Some(context) = context {
        let _ = context.close();
    }
}

pub fn select(local: bool) -> Result<(), JsValue> {
    if local && !allowed() {
        return Err(rejected(
            "Local speech requires the trusted localhost:1420 development app",
        ));
    }
    cancel();
    LOCAL.with(|state| state.borrow_mut().enabled = local);
    Ok(())
}

fn active(generation: SpeechGeneration) -> bool {
    LOCAL.with(|state| {
        let state = state.borrow();
        state.trusted_origin
            && (state.enabled || state.operation == OperationKind::Playback)
            && state.generation == generation
    })
}

fn begin(operation: OperationKind) -> Result<(SpeechGeneration, AbortController), JsValue> {
    if operation == OperationKind::Playback {
        if !allowed() {
            return Err(rejected("Local speech synthesis requires a trusted origin"));
        }
    } else {
        require_enabled()?;
    }
    if operation == OperationKind::Recording
        && LOCAL.with(|state| state.borrow().operation == OperationKind::Recording)
    {
        return Err(rejected("A local transcription is already running"));
    }
    if operation == OperationKind::Recording {
        cancel();
    }
    let abort = AbortController::new()?;
    let generation = LOCAL.with(|state| {
        let mut state = state.borrow_mut();
        state.generation = state.generation.next();
        state.abort = Some(abort.clone());
        state.operation = operation;
        state.capture.finishing = false;
        state.capture.vad = None;
        state.generation
    });
    Ok((generation, abort))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalSpeechCapabilities {
    pub synthesis: bool,
    pub recognition: bool,
}

pub async fn service_capabilities() -> Result<LocalSpeechCapabilities, JsValue> {
    require_enabled()?;
    let response = speech_environment()?
        .http
        .fetch("/v1/capabilities", "GET", None, None, None)
        .await?;
    let body = JsFuture::from(response.text()?)
        .await?
        .as_string()
        .unwrap_or_default();
    Ok(LocalSpeechCapabilities {
        synthesis: body.lines().any(|line| line == "synthesis=true"),
        recognition: body.lines().any(|line| line == "recognition=true"),
    })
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

async fn playback_blob(
    blob: Blob,
    generation: SpeechGeneration,
    abort: &AbortController,
) -> Result<(), JsValue> {
    let url = ObjectUrl::from_blob(&blob)?;
    let audio = match HtmlAudioElement::new_with_src(url.as_str()) {
        Ok(audio) => audio,
        Err(error) => {
            return Err(error);
        }
    };
    let owned = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return false;
        }
        state.playback.audio = Some(audio.clone());
        state.playback.audio_url = Some(url.into_string());
        true
    });
    if !owned {
        return Err(SpeechError::Cancelled.into());
    }
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let finished = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let failed = Rc::new(Cell::new(false));
    let on_end = {
        let resolver = resolver.clone();
        Closure::<dyn FnMut()>::new(move || {
            if let Some(resolve) = resolver.borrow().as_ref() {
                let _ = resolve.call0(&JsValue::NULL);
            }
        })
    };
    let on_error = {
        let resolver = resolver.clone();
        let failed = failed.clone();
        Closure::<dyn FnMut()>::new(move || {
            failed.set(true);
            if let Some(resolve) = resolver.borrow().as_ref() {
                let _ = resolve.call0(&JsValue::NULL);
            }
        })
    };
    let on_abort = {
        let resolver = resolver.clone();
        Closure::<dyn FnMut()>::new(move || {
            if let Some(resolve) = resolver.borrow().as_ref() {
                let _ = resolve.call0(&JsValue::NULL);
            }
        })
    };
    audio.set_onended(Some(on_end.as_ref().unchecked_ref()));
    audio.set_onerror(Some(on_error.as_ref().unchecked_ref()));
    let signal = abort.signal();
    signal.add_event_listener_with_callback("abort", on_abort.as_ref().unchecked_ref())?;
    let started = JsFuture::from(audio.play()?).await;
    if started.is_ok() {
        let _ = JsFuture::from(finished).await;
    }
    audio.set_onended(None);
    audio.set_onerror(None);
    let _ = signal.remove_event_listener_with_callback("abort", on_abort.as_ref().unchecked_ref());
    started?;
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if failed.get() {
        return Err(SpeechError::PlaybackFailed.into());
    }
    Ok(())
}

pub async fn play(text: &str) -> Result<String, JsValue> {
    play_with_waveform(text, |_| {}).await
}

pub async fn play_trusted_tts(text: &str) -> Result<String, JsValue> {
    play_impl(text, |_| {}).await
}

pub async fn play_with_waveform(
    text: &str,
    on_waveform: impl FnOnce(Vec<f32>),
) -> Result<String, JsValue> {
    require_enabled()?;
    play_impl(text, on_waveform).await
}

async fn play_impl(text: &str, on_waveform: impl FnOnce(Vec<f32>)) -> Result<String, JsValue> {
    if !allowed() {
        return Err(rejected("Local speech synthesis requires a trusted origin"));
    }
    if text.trim().is_empty() || text.len() > 4096 {
        return Err(rejected("Enter a short Mandarin phrase"));
    }
    cancel();
    let (generation, abort) = begin(OperationKind::Playback)?;
    let result = async {
        let response = speech_environment()?
            .http
            .fetch(
                "/v1/tts",
                "POST",
                Some("text/plain; charset=utf-8"),
                Some(&JsValue::from_str(text)),
                Some(&abort),
            )
            .await?;
        let blob: Blob = JsFuture::from(response.blob()?).await?.dyn_into()?;
        let size = blob.size();
        if !(44.0..=8_000_000.0).contains(&size) {
            return Err(rejected("Invalid WAV response size"));
        }
        if !active(generation) {
            return Err(SpeechError::Cancelled.into());
        }
        if let Ok(buffer) = JsFuture::from(blob.array_buffer()).await {
            if let Ok(buffer) = buffer.dyn_into::<ArrayBuffer>() {
                if let Ok(mut decoder) = AudioDecoder::new() {
                    let peaks = async {
                        let decoded = decoder.decode(&buffer).await?;
                        let channel = decoded.get_channel_data(0)?;
                        Ok::<_, JsValue>(waveform_peaks(&channel.to_vec(), 32))
                    }
                    .await;
                    decoder.close().await;
                    if active(generation) {
                        if let Ok(peaks) = peaks {
                            on_waveform(peaks);
                        }
                    }
                }
            }
        }
        playback_blob(blob, generation, &abort).await?;
        Ok("Local Mandarin WAV playback completed".to_owned())
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
}

pub fn download_recorded_wav(wav: &[u8]) -> Result<(), JsValue> {
    if !allowed()
        || wav.len() < 44
        || wav.len() > 8_000_000
        || &wav[..4] != b"RIFF"
        || &wav[8..12] != b"WAVE"
    {
        return Err(rejected("No valid locally recorded WAV to download"));
    }
    let blob = wav_blob(wav)?;
    let url = Url::create_object_url_with_blob(&blob)?;
    let result = (|| {
        let document = property(&global(), "document")?;
        let anchor = invoke(&document, "createElement", &[JsValue::from_str("a")])?;
        assign(&anchor, "href", &JsValue::from_str(&url))?;
        assign(
            &anchor,
            "download",
            &JsValue::from_str("zipeek-recording.wav"),
        )?;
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

pub async fn play_recorded_wav(wav: &[u8]) -> Result<(), JsValue> {
    require_enabled()?;
    if wav.len() < 44 || wav.len() > 8_000_000 {
        return Err(rejected("Invalid recorded WAV size"));
    }
    cancel();
    let (generation, abort) = begin(OperationKind::Playback)?;
    let result = async {
        let blob = wav_blob(wav)?;
        playback_blob(blob, generation, &abort).await
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
}

pub struct RecordedTranscription {
    pub wav: Vec<u8>,
    pub transcript: Result<String, JsValue>,
}

pub async fn transcribe_microphone_with_audio() -> Result<RecordedTranscription, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let result = async {
        let wav = capture(generation, 5_000, None).await?;
        let transcript = send_audio(&wav, generation, &abort).await;
        Ok(RecordedTranscription { wav, transcript })
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
}

pub async fn transcribe_microphone_with_auto_stop(
    mode: AutoStopMode,
) -> Result<RecordedTranscription, JsValue> {
    let (generation, abort) = begin(OperationKind::Recording)?;
    let (maximum_ms, detector) = mode.settings();
    let result = async {
        let wav = capture(generation, maximum_ms, Some(detector)).await?;
        let transcript = send_audio(&wav, generation, &abort).await;
        Ok(RecordedTranscription { wav, transcript })
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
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

pub async fn transcribe_recording(url: &str) -> Result<String, JsValue> {
    require_enabled()?;
    if !url.starts_with("blob:") {
        return Err(rejected(
            "Only an in-memory browser recording may be transcribed",
        ));
    }
    let (generation, abort) = begin(OperationKind::Recording)?;
    let result = async {
        let response = speech_environment()?.http.object_url_response(url).await?;
        let data = JsFuture::from(response.array_buffer()?)
            .await?
            .dyn_into::<ArrayBuffer>()?;
        if data.byte_length() == 0 || data.byte_length() > 8_000_000 {
            return Err(rejected("Recording exceeds local transcription size limit"));
        }
        let wav = decode_audio(data).await?;
        send_audio(&wav, generation, &abort).await
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
}

pub async fn transcribe_microphone() -> Result<String, JsValue> {
    transcribe_microphone_with_audio().await?.transcript
}

async fn capture(
    generation: SpeechGeneration,
    maximum_ms: i32,
    vad_config: Option<VadConfig>,
) -> Result<Vec<u8>, JsValue> {
    let environment = speech_environment()?;
    let navigator = environment.navigator;
    let devices = navigator.media_devices()?;
    let constraints = MediaStreamConstraints::new();
    constraints.set_audio_bool(true);
    constraints.set_video_bool(false);
    let stream = JsFuture::from(
        devices
            .get_user_media_with_constraints(&constraints)
            .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?,
    )
    .await
    .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?
    .dyn_into::<MediaStream>()?;
    LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation == generation {
            state.capture.microphone = Some(stream.clone());
        }
    });
    if !active(generation) {
        stop_tracks(&stream);
        return Err(SpeechError::Cancelled.into());
    }
    if let Ok(context) = AudioContext::new() {
        if let (Ok(source), Ok(analyser)) = (
            context.create_media_stream_source(&stream),
            context.create_analyser(),
        ) {
            analyser.set_fft_size(512);
            if source.connect_with_audio_node(&analyser).is_ok() {
                LOCAL.with(|cell| {
                    let mut state = cell.borrow_mut();
                    if state.generation == generation {
                        state.capture.audio_context = Some(context.clone());
                        state.capture.audio_source = Some(source);
                        state.capture.analyser = Some(analyser);
                        state.capture.vad = vad_config.map(SpeechStopDetector::new);
                    }
                });
            }
        }
        if !LOCAL.with(|cell| cell.borrow().capture.audio_context.is_some()) {
            let _ = context.close();
        }
    }
    let recorder = MediaRecorder::new_with_media_stream(&stream)
        .map_err(|error| JsValue::from(SpeechError::from_browser_error(&error)))?;
    let chunks = Rc::new(RefCell::new(Vec::<Blob>::new()));
    let on_data = {
        let chunks = chunks.clone();
        Closure::<dyn FnMut(BlobEvent)>::new(move |event: BlobEvent| {
            if let Some(blob) = event.data() {
                if blob.size() > 0.0 {
                    chunks.borrow_mut().push(blob);
                }
            }
        })
    };
    recorder.set_ondataavailable(Some(on_data.as_ref().unchecked_ref()));
    recorder.start()?;
    let window = environment.window;
    let mut deadline = None;
    let timer = Promise::new(&mut |resolve, reject| {
        LOCAL.with(|cell| {
            let mut state = cell.borrow_mut();
            if state.generation == generation {
                state.capture.recording_stop = Some(resolve.clone());
            }
        });
        match media::RecordingDeadline::new(&window, &resolve, maximum_ms) {
            Ok(timer) => deadline = Some(timer),
            Err(error) => {
                let _ = reject.call1(&JsValue::UNDEFINED, &error);
            }
        }
    });
    let deadline_result = JsFuture::from(timer).await;
    drop(deadline);
    if let Err(error) = deadline_result {
        let _ = recorder.stop();
        recorder.set_ondataavailable(None);
        return Err(error);
    }
    let no_speech = LOCAL.with(|cell| {
        let state = cell.borrow();
        state.generation == generation
            && state
                .capture
                .vad
                .as_ref()
                .is_some_and(|vad| !vad.heard_speech())
    });
    release_audio_meter(generation);
    if !active(generation) {
        let _ = recorder.stop();
        recorder.set_ondataavailable(None);
        return Err(SpeechError::Cancelled.into());
    }
    let resolver = Rc::new(RefCell::new(None::<Function>));
    let stopped = Promise::new(&mut {
        let resolver = resolver.clone();
        move |resolve, _reject| {
            *resolver.borrow_mut() = Some(resolve);
        }
    });
    let on_stop = Closure::<dyn FnMut()>::new(move || {
        if let Some(resolve) = resolver.borrow().as_ref() {
            let _ = resolve.call0(&JsValue::NULL);
        }
    });
    recorder.set_onstop(Some(on_stop.as_ref().unchecked_ref()));
    let stop_result = recorder.stop();
    if stop_result.is_ok() {
        let _ = JsFuture::from(stopped).await;
    }
    recorder.set_onstop(None);
    recorder.set_ondataavailable(None);
    stop_result?;
    stop_tracks(&stream);
    LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation == generation {
            state.capture.microphone = None;
        }
    });
    if !active(generation) {
        return Err(SpeechError::Cancelled.into());
    }
    if no_speech {
        return Err(rejected("No speech detected"));
    }
    let parts = Array::new();
    for chunk in chunks.borrow().iter() {
        parts.push(chunk.as_ref());
    }
    let blob = Blob::new_with_blob_sequence(&parts)?;
    let data = JsFuture::from(blob.array_buffer())
        .await?
        .dyn_into::<ArrayBuffer>()?;
    if data.byte_length() == 0 || data.byte_length() > 8_000_000 {
        return Err(SpeechError::InvalidAudio.into());
    }
    decode_audio(data).await
}

#[cfg(test)]
mod tests {
    use web_sys::BlobPropertyBag;

    use super::*;

    #[test]
    fn generation_is_an_opaque_monotonic_token() {
        assert_eq!(SpeechGeneration(0).next(), SpeechGeneration(1));
        assert_eq!(SpeechGeneration(u64::MAX).next(), SpeechGeneration(0));
        assert_ne!(SpeechGeneration(1), SpeechGeneration(2));
    }

    #[test]
    fn operation_modes_are_distinct() {
        assert_ne!(OperationKind::Recording, OperationKind::Playback);
        assert_eq!(OperationKind::default(), OperationKind::Idle);
    }

    #[test]
    fn origin_must_match_an_explicit_development_origin() {
        assert!(valid_origin("http://localhost:1420"));
        assert!(valid_origin("http://localhost.:1420"));
        assert!(valid_origin("http://127.0.0.1:1420"));
        assert!(!valid_origin("http://localhost:1421"));
        assert!(!valid_origin("http://localhost.:1421"));
        assert!(!valid_origin("http://localhost..:1420"));
        assert!(!valid_origin("http://localhost.:1420.evil.test"));
        assert!(!valid_origin("http://localhost.:1420@evil.test"));
        assert!(!valid_origin("https://localhost:1420"));
        assert!(!valid_origin("http://localhost:1420.evil.test"));
    }
}

#[derive(Clone, PartialEq)]
pub struct MatchingAudio {
    pub url: String,
    pub peaks: Vec<f32>,
    pub duration_seconds: f64,
}

fn microphone_rms_peaks(samples: &[f32], columns: usize) -> Vec<f32> {
    if samples.is_empty() || columns == 0 {
        return Vec::new();
    }
    (0..columns)
        .map(|column| {
            let start = column * samples.len() / columns;
            let end = ((column + 1) * samples.len() / columns)
                .max(start + 1)
                .min(samples.len());
            let window = &samples[start..end];
            let power = window
                .iter()
                .copied()
                .filter(|sample| sample.is_finite())
                .map(|sample| sample * sample)
                .sum::<f32>()
                / window.len() as f32;
            ((power.sqrt() - 0.012).max(0.0) * 6.0).clamp(0.0, 1.0)
        })
        .collect()
}

fn waveform_peaks(samples: &[f32], columns: usize) -> Vec<f32> {
    if samples.is_empty() || columns == 0 {
        return Vec::new();
    }
    let mut peaks = (0..columns)
        .map(|column| {
            let start = column * samples.len() / columns;
            let end = ((column + 1) * samples.len() / columns)
                .max(start + 1)
                .min(samples.len());
            samples[start..end]
                .iter()
                .copied()
                .filter(|value| value.is_finite())
                .map(f32::abs)
                .fold(0.0_f32, f32::max)
        })
        .collect::<Vec<_>>();
    let maximum = peaks.iter().copied().fold(0.0_f32, f32::max);
    if maximum > 0.0 {
        for peak in &mut peaks {
            *peak = (*peak / maximum).clamp(0.0, 1.0);
        }
    }
    peaks
}

pub async fn prepare_matching_audio(text: &str) -> Result<MatchingAudio, JsValue> {
    prepare_audio_with_limit(text, 256, 30.0).await
}

pub async fn prepare_record_reference_audio(text: &str) -> Result<MatchingAudio, JsValue> {
    if text.chars().count() > 200 {
        return Err(rejected("Reference text exceeds 200 characters"));
    }
    prepare_audio_with_limit(text, 4096, 90.0).await
}

async fn prepare_audio_with_limit(
    text: &str,
    limit: usize,
    max_duration: f64,
) -> Result<MatchingAudio, JsValue> {
    require_enabled()?;
    if text.trim().is_empty() || text.len() > limit || text.chars().any(char::is_control) {
        return Err(rejected("Invalid matching audio text"));
    }
    let response = speech_environment()?
        .http
        .fetch(
            "/v1/tts",
            "POST",
            Some("text/plain; charset=utf-8"),
            Some(&JsValue::from_str(text)),
            None,
        )
        .await?;
    let raw: ArrayBuffer = JsFuture::from(response.array_buffer()?).await?.dyn_into()?;
    if !(44..=8_000_000).contains(&raw.byte_length()) {
        return Err(rejected("Invalid matching audio size"));
    }
    let mut decoder = AudioDecoder::new()?;
    let decoded = async {
        let copy = raw.slice(0);
        let audio = decoder.decode(&copy).await?;
        let duration = audio.duration();
        let channels = f64::from(audio.number_of_channels());
        let samples = audio.length() as usize;
        if !(0.05..=max_duration).contains(&duration)
            || !(1.0..=2.0).contains(&channels)
            || samples == 0
        {
            return Err(rejected("Invalid decoded matching audio"));
        }
        let pcm = audio.get_channel_data(0)?;
        let peaks = waveform_peaks(&pcm, 32);
        let parts = Array::new();
        parts.push(&raw);
        let options = BlobPropertyBag::new();
        options.set_type("audio/wav");
        let blob = Blob::new_with_u8_array_sequence_and_options(&parts, &options)?;
        let url = ObjectUrl::from_blob(&blob)?;
        Ok(MatchingAudio {
            url: url.into_string(),
            peaks,
            duration_seconds: duration,
        })
    }
    .await;
    decoder.close().await;
    decoded
}

pub async fn play_prepared_reference(audio: &MatchingAudio) -> Result<(), JsValue> {
    require_enabled()?;
    cancel();
    let (generation, abort) = begin(OperationKind::Playback)?;
    let result = async {
        let response = speech_environment()?
            .http
            .object_url_response(&audio.url)
            .await?;
        let blob: Blob = JsFuture::from(response.blob()?).await?.dyn_into()?;
        playback_blob(blob, generation, &abort).await
    }
    .await;
    if active(generation) {
        cancel();
    }
    result
}

pub fn dispose_matching_audio(audio: &MatchingAudio) {
    revoke(&audio.url);
}

pub async fn play_matching_audio(audio: &MatchingAudio) -> Result<(), JsValue> {
    require_enabled()?;
    cancel();
    let element = HtmlAudioElement::new_with_src(&audio.url)?;
    LOCAL.with(|cell| cell.borrow_mut().playback.audio = Some(element.clone()));
    JsFuture::from(element.play()?).await?;
    Ok(())
}

#[cfg(test)]
mod matching_waveform_tests {
    use super::{microphone_rms_peaks, waveform_peaks};

    #[test]
    fn peaks_are_normalized_and_bounded() {
        assert!(waveform_peaks(&[], 32).is_empty());
        assert!(
            microphone_rms_peaks(&[0.0; 512], 32)
                .iter()
                .all(|value| *value == 0.0)
        );
        assert!(
            microphone_rms_peaks(&[0.005; 512], 32)
                .iter()
                .all(|value| *value == 0.0)
        );
        assert!(
            microphone_rms_peaks(&[0.3; 512], 32)
                .iter()
                .all(|value| *value > 0.0)
        );
        assert!(
            waveform_peaks(&[0.0; 64], 4)
                .iter()
                .all(|value| *value == 0.0)
        );
        assert_eq!(waveform_peaks(&[0.0, 0.5, 1.0, -0.25], 2), vec![0.5, 1.0]);
        assert!(
            waveform_peaks(&[f32::NAN, 0.3], 4)
                .iter()
                .all(|value| value.is_finite())
        );
    }
}
