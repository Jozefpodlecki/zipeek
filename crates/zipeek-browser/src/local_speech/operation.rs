use std::{cell::RefCell, mem::take, rc::Rc};

use super::{browser_api, error::SpeechError, vad::SpeechStopDetector};
use crate::audio::PlaybackMedia;
use crate::microphone::stop_tracks;
use js_sys::Function;
use wasm_bindgen::JsValue;
use web_sys::{
    AbortController, AnalyserNode, AudioContext, MediaStream, MediaStreamAudioSourceNode,
    Navigator, Url, Window,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct SpeechGeneration(u64);

impl SpeechGeneration {
    fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum OperationKind {
    #[default]
    Idle,
    Playback,
    Recording,
}

#[derive(Default)]
enum ActiveOperation {
    #[default]
    Idle,
    Playback(AbortController),
    Recording(AbortController),
}

impl ActiveOperation {
    fn kind(&self) -> OperationKind {
        match self {
            Self::Idle => OperationKind::Idle,
            Self::Playback(_) => OperationKind::Playback,
            Self::Recording(_) => OperationKind::Recording,
        }
    }

    fn abort(self) {
        match self {
            Self::Idle => {}
            Self::Playback(controller) | Self::Recording(controller) => controller.abort(),
        }
    }
}

#[derive(Default)]
pub(super) struct CaptureState {
    pub(super) microphone: Option<MediaStream>,
    pub(super) audio_context: Option<AudioContext>,
    pub(super) analyser: Option<AnalyserNode>,
    pub(super) audio_source: Option<MediaStreamAudioSourceNode>,
    pub(super) recording_stop: Option<Function>,
    pub(super) finishing: bool,
    pub(super) vad: Option<SpeechStopDetector>,
}

#[derive(Default)]
pub(super) struct LocalState {
    environment: Option<SpeechEnvironment>,
    trusted_origin: bool,
    pub(super) generation: SpeechGeneration,
    operation: ActiveOperation,
    pub(super) playback: Option<Rc<PlaybackMedia>>,
    pub(super) capture: CaptureState,
}

thread_local! {
    pub(super) static LOCAL: RefCell<LocalState> = RefCell::new(LocalState::default());
}

pub(super) fn rejected(message: &str) -> JsValue {
    JsValue::from_str(message)
}

fn valid_origin(origin: &str) -> bool {
    matches!(
        origin,
        "http://localhost:1420"
            | "http://localhost.:1420"
            | "http://127.0.0.1:1420"
            | "https://localhost:1420"
            | "https://127.0.0.1:1420"
    )
}

#[derive(Clone)]
pub(super) struct SpeechEnvironment {
    pub(super) window: Window,
    pub(super) navigator: Navigator,
    pub(super) http: browser_api::SpeechHttp,
}

pub(super) fn speech_environment() -> Result<SpeechEnvironment, JsValue> {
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
    });
}

pub fn allowed() -> bool {
    LOCAL.with(|state| state.borrow().trusted_origin)
}

pub(super) fn require_available() -> Result<(), JsValue> {
    if allowed() {
        Ok(())
    } else {
        Err(rejected(
            "Local speech requires a trusted application origin",
        ))
    }
}

pub(super) fn revoke(url: &str) {
    let _ = Url::revoke_object_url(url);
}

pub fn cancel() {
    let (operation, playback, capture) = LOCAL.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation = state.generation.next();
        (
            take(&mut state.operation),
            take(&mut state.playback),
            take(&mut state.capture),
        )
    });
    let CaptureState {
        microphone,
        audio_context,
        recording_stop,
        ..
    } = capture;
    if let Some(stop) = recording_stop {
        let _ = stop.call0(&JsValue::NULL);
    }
    if let Some(context) = audio_context {
        let _ = context.close();
    }
    operation.abort();
    if let Some(media) = playback {
        media.stop();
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

impl LocalState {
    pub(super) fn operation_kind(&self) -> OperationKind {
        self.operation.kind()
    }
}

pub(super) fn release_audio_meter(generation: SpeechGeneration) {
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

pub(super) fn active(generation: SpeechGeneration) -> bool {
    LOCAL.with(|state| {
        let state = state.borrow();
        state.trusted_origin && state.generation == generation
    })
}

pub(super) fn begin(
    operation: OperationKind,
) -> Result<(SpeechGeneration, AbortController), JsValue> {
    if operation == OperationKind::Playback {
        if !allowed() {
            return Err(rejected("Local speech synthesis requires a trusted origin"));
        }
    } else {
        require_available()?;
    }
    if operation == OperationKind::Recording
        && LOCAL.with(|state| state.borrow().operation.kind() == OperationKind::Recording)
    {
        return Err(rejected("A local transcription is already running"));
    }
    let abort = AbortController::new()?;
    cancel();
    let generation = LOCAL.with(|state| {
        let mut state = state.borrow_mut();
        state.generation = state.generation.next();
        state.operation = match operation {
            OperationKind::Playback => ActiveOperation::Playback(abort.clone()),
            OperationKind::Recording => ActiveOperation::Recording(abort.clone()),
            OperationKind::Idle => ActiveOperation::Idle,
        };
        state.capture.finishing = false;
        state.capture.vad = None;
        state.generation
    });
    Ok((generation, abort))
}

#[cfg(test)]
mod tests {
    use super::{OperationKind, SpeechGeneration, valid_origin};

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
        assert!(valid_origin("https://localhost:1420"));
        assert!(!valid_origin("http://localhost:1420.evil.test"));
    }
}
