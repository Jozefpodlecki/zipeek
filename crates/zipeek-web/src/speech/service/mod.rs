mod audio_index;
mod browser;
mod local;
mod recorded;
mod state;

use crate::settings::PreferencesService;
use crate::speech::browser_stt::{self, BrowserRecognition, RecognitionError};
use crate::speech::{
    NoSpeechProvider, SpeechAvailability, SpeechOperation, SpeechProvider, TtsProvider,
};
use futures::channel::oneshot;
use serde::{Deserialize, Serialize};
use std::{
    cell::{Cell, RefCell},
    error::Error,
    fmt,
    rc::Rc,
};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_sys::Window;
use zipeek_browser::local_speech;

use crate::platform::performance_clock::PerformanceClock;
use crate::shared::notifications::SpeechNotification;
use crate::shared::notifications::SpeechNotifications;
use browser::BrowserSpeechService;
use local::LocalSpeechService;
use recorded::RecordedSpeechService;
use state::SpeechState;

#[derive(Clone, Debug, PartialEq)]
pub enum SpeechError {
    InvalidText,
    Cancelled,
    PlaybackFailed,
    RecordedPlayback(String),
    NoProvider(NoSpeechProvider),
    Preferences(String),
    Local(JsValue),
    Recognition(RecognitionError),
    BrowserUnavailable,
    Browser(JsValue),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProvider(error) => error.fmt(formatter),
            Self::Preferences(error) => {
                write!(formatter, "Speech preferences unavailable: {error}")
            }
            Self::Recognition(error) => error.fmt(formatter),
            Self::Local(error) => match error.as_string() {
                Some(message) => write!(formatter, "Local speech failed: {message}"),
                None => write!(formatter, "Local speech failed: {error:?}"),
            },
            Self::Cancelled => formatter.write_str("Speech operation cancelled"),
            Self::PlaybackFailed => formatter.write_str("Browser speech playback failed"),
            Self::RecordedPlayback(error) => write!(formatter, "Recorded speech playback failed: {error}"),
            Self::InvalidText => formatter.write_str("No valid Mandarin text to pronounce"),
            Self::BrowserUnavailable => {
                formatter.write_str("Browser speech synthesis is unavailable")
            }
            Self::Browser(error) => write!(formatter, "Browser speech synthesis failed: {error:?}"),
        }
    }
}

impl From<JsValue> for SpeechError {
    fn from(error: JsValue) -> Self {
        Self::Browser(error)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MicrophoneStatus {
    Starting,
    Recording(Option<f32>),
    Processing,
}

pub const E2E_SETTINGS_KEY: &str = "zipeek.e2e.settings.v1";
pub const E2E_SPEECH_EVENTS_KEY: &str = "zipeek.e2e.speech.events.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpeechMode {
    #[default]
    Browser,
    Silent,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct E2eSettings {
    speech: Option<String>,
}

pub fn speech_mode(settings: Option<&str>, e2e_build: bool) -> SpeechMode {
    if !e2e_build {
        return SpeechMode::Browser;
    }
    let parsed = settings.and_then(|value| serde_json::from_str::<E2eSettings>(value).ok());
    match parsed.and_then(|settings| settings.speech) {
        Some(value) if value == "silent" => SpeechMode::Silent,
        _ => SpeechMode::Browser,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
enum SpeechEvent {
    Speak { text: String, language: String },
    Cancel,
}

#[derive(Clone)]
pub struct SpeechService {
    window: Window,
    preferences: PreferencesService,
    recognition: Rc<RefCell<Option<BrowserRecognition>>>,
    recognition_generation: Rc<Cell<u64>>,
    browser: BrowserSpeechService,
    local: LocalSpeechService,
    recorded: RecordedSpeechService,
    clock: PerformanceClock,
    mode: SpeechMode,
    notifications: SpeechNotifications,
    state: Rc<SpeechState>,
}

impl fmt::Debug for SpeechService {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SpeechService")
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl SpeechService {
    pub fn new(
        window: Window,
        clock: PerformanceClock,
        mode: SpeechMode,
        notifications: SpeechNotifications,
        preferences: PreferencesService,
    ) -> Self {
        let browser = BrowserSpeechService::new(&window);
        let recorded = RecordedSpeechService::new(&window);
        Self {
            window,
            preferences,
            recognition: Rc::default(),
            recognition_generation: Rc::default(),
            browser,
            local: LocalSpeechService,
            recorded,
            clock,
            mode,
            notifications,
            state: Rc::new(SpeechState::default()),
        }
    }

    fn record(&self, event: SpeechEvent) {
        if let Some(storage) = self.window.session_storage().ok().flatten() {
            let mut events = storage
                .get_item(E2E_SPEECH_EVENTS_KEY)
                .ok()
                .flatten()
                .and_then(|value| serde_json::from_str::<Vec<SpeechEvent>>(&value).ok())
                .unwrap_or_default();
            events.push(event);
            if let Ok(serialized) = serde_json::to_string(&events) {
                let _ = storage.set_item(E2E_SPEECH_EVENTS_KEY, &serialized);
            }
        }
    }

    pub fn speak_mandarin(&self, hanzi: &str) -> Result<(), SpeechError> {
        self.speak(hanzi, "zh-CN")
    }

    pub fn speak_mandarin_with_reading(
        &self,
        hanzi: &str,
        reading: &str,
    ) -> Result<(), SpeechError> {
        self.speak_with_reading(hanzi, "zh-CN", Some(reading))
    }

    pub fn speak(&self, text: &str, language: &str) -> Result<(), SpeechError> {
        self.speak_with_reading(text, language, None)
    }

    pub fn speak_mandarin_tracked(
        &self,
        text: &str,
    ) -> Result<oneshot::Receiver<Result<(), SpeechError>>, SpeechError> {
        let (sender, receiver) = oneshot::channel();
        self.start_playback(text, "zh-CN", None, Some(sender))?;
        Ok(receiver)
    }

    fn speak_with_reading(
        &self,
        text: &str,
        language: &str,
        reading: Option<&str>,
    ) -> Result<(), SpeechError> {
        self.start_playback(text, language, reading, None)
    }

    fn start_playback(
        &self,
        text: &str,
        language: &str,
        reading: Option<&str>,
        completion: Option<oneshot::Sender<Result<(), SpeechError>>>,
    ) -> Result<(), SpeechError> {
        if text.trim().is_empty() || text.chars().count() > 128 {
            return Err(SpeechError::InvalidText);
        }
        let request_id = self.state.begin_playback(completion);
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            self.record(SpeechEvent::Speak {
                text: text.to_owned(),
                language: language.to_owned(),
            });
            self.state.complete_playback(request_id, Ok(()));
            return Ok(());
        }
        self.recorded.cancel();
        self.local.cancel();
        self.browser.cancel();
        let preferences = match self.preferences.read_checked() {
            Ok(preferences) => preferences,
            Err(error) => {
                let error = SpeechError::Preferences(error);
                self.state.complete_playback(request_id, Err(error.clone()));
                return Err(error);
            }
        };
        let preferred = preferences.tts_provider;
        if language == "zh-CN"
            && (preferred == TtsProvider::Local
                || !self.browser.available(language))
            && self.clock.now_ms() >= self.state.recorded_retry_after_ms.get()
        {
            let service = self.clone();
            let text = text.to_owned();
            let reading = reading.map(str::to_owned);
            spawn_local(async move {
                let started = Cell::new(false);
                let result = service
                    .recorded
                    .play(&text, reading.as_deref(), request_id, &service.state, || {
                        started.set(true);
                    })
                    .await;
                if !service.state.is_current(request_id) {
                    return;
                }
                match result {
                    Ok(true) => {
                        service.state.complete_playback(request_id, Ok(()));
                        return;
                    }
                    Ok(false) => {}
                    Err(error) => {
                        log::warn!("Recorded Mandarin playback failed: {error}");
                        service
                            .state
                            .recorded_retry_after_ms
                            .set(service.clock.now_ms() + 30_000.0);
                        service.recorded.clear_failed_loads();
                        if started.get() {
                            service.state.complete_playback(
                                request_id,
                                Err(SpeechError::RecordedPlayback(error)),
                            );
                            service.state.announce_once(
                                &service.notifications,
                                SpeechNotification::Unavailable,
                            );
                            return;
                        }
                    }
                }
                if let Err(error) = service.speak_fallback(&text, "zh-CN", preferred, request_id) {
                    log::warn!("Mandarin fallback failed: {error}");
                    service.state.complete_playback(request_id, Err(error));
                }
            });
            return Ok(());
        }
        let result = self.speak_fallback(text, language, preferred, request_id);
        if let Err(error) = &result {
            self.state.complete_playback(request_id, Err(error.clone()));
        }
        result
    }

    fn speak_fallback(
        &self,
        text: &str,
        language: &str,
        preferred: TtsProvider,
        request_id: u64,
    ) -> Result<(), SpeechError> {
        let local_candidate = should_try_local(
            language,
            self.local.available(),
            self.clock.now_ms(),
            self.state.retry_after_ms.get(),
        );
        if preferred == TtsProvider::Browser && self.browser.available(language) {
            let fallback = self.clone();
            let fallback_text = text.to_owned();
            let failed: Option<Rc<dyn Fn()>> = local_candidate.then(|| {
                Rc::new(move || fallback.play_local(&fallback_text, request_id, false)) as Rc<dyn Fn()>
            });
            let result = self.browser.speak(
                text,
                language,
                request_id,
                failed,
                &self.notifications,
                &self.state,
            );
            if result.is_err() && local_candidate {
                self.play_local(text, request_id, false);
                return Ok(());
            }
            return result;
        }
        if local_candidate {
            self.play_local(text, request_id, true);
            return Ok(());
        }
        self.local.cancel();
        let result = self.browser.speak(
            text,
            language,
            request_id,
            None,
            &self.notifications,
            &self.state,
        );
        if result.is_err() && language == "zh-CN" {
            self.state
                .announce_once(&self.notifications, SpeechNotification::Unavailable);
        }
        result
    }

    fn play_local(&self, text: &str, request_id: u64, browser_fallback: bool) {
        if !self.state.is_current(request_id) {
            return;
        }
        self.browser.cancel();
        let service = self.clone();
        let text = text.to_owned();
        spawn_local(async move {
            if !service.state.is_current(request_id) {
                return;
            }
            let started = Cell::new(false);
            let result = service.local.play(&text, || started.set(true)).await;
            if !service.state.is_current(request_id) {
                return;
            }
            match result {
                Ok(()) => {
                    service.state.retry_after_ms.set(0.0);
                    service.state.complete_playback(request_id, Ok(()));
                }
                Err(error) => {
                    log::warn!("Local Mandarin playback failed: {error:?}");
                    service
                        .state
                        .retry_after_ms
                        .set(service.clock.now_ms() + 60_000.0);
                    let result = if browser_fallback && !started.get() {
                        service.browser.speak(
                            &text,
                            "zh-CN",
                            request_id,
                            None,
                            &service.notifications,
                            &service.state,
                        )
                    } else {
                        Err(SpeechError::Local(error))
                    };
                    if let Err(error) = result {
                        log::warn!("Speech unavailable: {error}");
                        service.state.complete_playback(request_id, Err(error));
                        service
                            .state
                            .announce_once(&service.notifications, SpeechNotification::Unavailable);
                    }
                }
            }
        });
    }

    pub async fn require_waveform(&self) -> Result<(), SpeechError> {
        let preferences = self
            .preferences
            .read_checked()
            .map_err(SpeechError::Preferences)?;
        let local = if local_speech::allowed() {
            match local_speech::service_capabilities().await {
                Ok(capabilities) => capabilities.synthesis,
                Err(error) => {
                    log::debug!("Local TTS availability check failed: {error:?}");
                    false
                }
            }
        } else {
            false
        };
        SpeechOperation::Waveform
            .select(
                preferences.tts_provider.into(),
                SpeechAvailability {
                    browser: self.browser.available("zh-CN"),
                    local,
                },
            )
            .map(|_| ())
            .map_err(SpeechError::NoProvider)
    }

    pub async fn stt_provider(
        &self,
        operation: SpeechOperation,
    ) -> Result<SpeechProvider, SpeechError> {
        let preferences = self
            .preferences
            .read_checked()
            .map_err(SpeechError::Preferences)?;
        let browser = browser_stt::available(&self.window);
        let preferred = preferences.stt_provider.into();
        if preferred == SpeechProvider::Browser && browser && operation.browser_supported() {
            return Ok(SpeechProvider::Browser);
        }
        let local = if local_speech::allowed() {
            match local_speech::service_capabilities().await {
                Ok(capabilities) => capabilities.recognition,
                Err(error) => {
                    log::debug!("Local STT availability check failed: {error:?}");
                    false
                }
            }
        } else {
            false
        };
        operation
            .select(preferred, SpeechAvailability { browser, local })
            .map_err(SpeechError::NoProvider)
    }

    async fn browser_recognition(&self, request: u64) -> Result<String, SpeechError> {
        let (sender, receiver) = oneshot::channel();
        let recognition =
            BrowserRecognition::start(&self.window, sender).map_err(SpeechError::Recognition)?;
        *self.recognition.borrow_mut() = Some(recognition);
        let result = receiver.await.unwrap_or(Err(RecognitionError::Cancelled));
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Recognition(RecognitionError::Cancelled));
        }
        self.recognition.borrow_mut().take();
        result.map_err(SpeechError::Recognition)
    }

    pub fn microphone_status(&self) -> MicrophoneStatus {
        if local_speech::microphone_processing() {
            MicrophoneStatus::Processing
        } else if local_speech::microphone_recording() {
            MicrophoneStatus::Recording(local_speech::microphone_level())
        } else {
            MicrophoneStatus::Starting
        }
    }

    pub fn finish_microphone_recording(&self) -> bool {
        local_speech::finish_microphone_recording()
    }

    pub async fn recognize_microphone(
        &self,
        provider: SpeechProvider,
        on_provider: impl Fn(SpeechProvider),
    ) -> Result<String, SpeechError> {
        let request = self.recognition_generation.get().wrapping_add(1);
        self.recognition_generation.set(request);
        self.recognition.borrow_mut().take();
        on_provider(provider);
        let result = match provider {
            SpeechProvider::Local => local_speech::transcribe_microphone()
                .await
                .map_err(SpeechError::Local),
            SpeechProvider::Browser => self.browser_recognition(request).await,
        };
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Recognition(RecognitionError::Cancelled));
        }
        let result = match result {
            Err(error @ SpeechError::Recognition(
                RecognitionError::Unavailable | RecognitionError::Failed(_),
            )) if local_speech::allowed() => {
                let local_available = local_speech::service_capabilities()
                    .await
                    .is_ok_and(|capabilities| capabilities.recognition);
                if self.recognition_generation.get() != request {
                    return Err(SpeechError::Cancelled);
                }
                if local_available {
                    log::debug!("Browser recognition could not start; trying local recognition");
                    on_provider(SpeechProvider::Local);
                    local_speech::transcribe_microphone()
                        .await
                        .map_err(SpeechError::Local)
                } else {
                    Err(error)
                }
            }
            result => result,
        };
        if self.recognition_generation.get() != request {
            return Err(SpeechError::Cancelled);
        }
        result
    }

    pub fn cancel(&self) -> Result<(), SpeechError> {
        self.recognition_generation
            .set(self.recognition_generation.get().wrapping_add(1));
        self.recognition.borrow_mut().take();
        self.state.next_request();
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            return Ok(());
        }
        self.recorded.cancel();
        self.local.cancel();
        self.browser.cancel();
        Ok(())
    }
}

fn should_try_local(language: &str, trusted: bool, now_ms: f64, retry_after_ms: f64) -> bool {
    language == "zh-CN" && trusted && now_ms >= retry_after_ms
}

impl PartialEq for SpeechService {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}

impl Error for SpeechError {}

