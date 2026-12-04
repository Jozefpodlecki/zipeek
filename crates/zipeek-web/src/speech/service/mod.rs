mod audio_index;
mod browser;
mod local;
mod recorded;
mod state;

use serde::{Deserialize, Serialize};
use std::{fmt, rc::Rc};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::spawn_local;
use web_sys::Window;

use crate::platform::performance_clock::PerformanceClock;
use crate::shared::notifications::SpeechNotification;
use crate::shared::notifications::SpeechNotifications;
use browser::BrowserSpeechService;
use local::LocalSpeechService;
use recorded::RecordedSpeechService;
use state::SpeechState;

#[derive(Clone, Debug)]
pub enum SpeechError {
    InvalidText,
    BrowserUnavailable,
    Browser(JsValue),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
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
    ) -> Self {
        let browser = BrowserSpeechService::new(&window);
        let recorded = RecordedSpeechService::new(&window);
        Self {
            window,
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

    fn speak_with_reading(
        &self,
        text: &str,
        language: &str,
        reading: Option<&str>,
    ) -> Result<(), SpeechError> {
        if text.trim().is_empty() || text.chars().count() > 128 {
            return Err(SpeechError::InvalidText);
        }
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            self.record(SpeechEvent::Speak {
                text: text.to_owned(),
                language: language.to_owned(),
            });
            return Ok(());
        }
        let request_id = self.state.next_request();
        self.recorded.cancel();
        self.local.cancel();
        self.browser.cancel();
        if language == "zh-CN" && self.clock.now_ms() >= self.state.recorded_retry_after_ms.get() {
            let service = self.clone();
            let text = text.to_owned();
            let reading = reading.map(str::to_owned);
            spawn_local(async move {
                let result = service
                    .recorded
                    .play(&text, reading.as_deref(), request_id, &service.state)
                    .await;
                if !service.state.is_current(request_id) {
                    return;
                }
                match result {
                    Ok(true) => return,
                    Ok(false) => {}
                    Err(error) => {
                        log::warn!("Recorded Mandarin playback failed: {error}");
                        service
                            .state
                            .recorded_retry_after_ms
                            .set(service.clock.now_ms() + 30_000.0);
                        service.recorded.clear_failed_loads();
                    }
                }
                if let Err(error) = service.speak_fallback(&text, "zh-CN", request_id) {
                    log::warn!("Mandarin fallback failed: {error}");
                }
            });
            return Ok(());
        }
        self.speak_fallback(text, language, request_id)
    }

    fn speak_fallback(
        &self,
        text: &str,
        language: &str,
        request_id: u64,
    ) -> Result<(), SpeechError> {
        let local_candidate = language == "zh-CN" && self.local.available();
        if should_try_local(
            language,
            local_candidate,
            self.clock.now_ms(),
            self.state.retry_after_ms.get(),
        ) {
            self.browser.cancel();
            let text = text.to_owned();
            let browser = self.browser.clone();
            let local = self.local.clone();
            let notifications = self.notifications.clone();
            let state = self.state.clone();
            let clock = self.clock.clone();
            spawn_local(async move {
                let result = local.play(&text).await;
                if !state.is_current(request_id) {
                    return;
                }
                match result {
                    Ok(()) => state.retry_after_ms.set(0.0),
                    Err(error) => {
                        log::warn!("Local Mandarin playback failed: {error:?}");
                        state.retry_after_ms.set(clock.now_ms() + 60_000.0);
                        if let Err(error) =
                            browser.speak(&text, "zh-CN", request_id, true, &notifications, &state)
                        {
                            log::warn!("Browser Mandarin fallback unavailable: {error}");
                            state.announce_once(&notifications, SpeechNotification::Unavailable);
                        }
                    }
                }
            });
            return Ok(());
        }
        self.local.cancel();
        let result = self.browser.speak(
            text,
            language,
            request_id,
            local_candidate,
            &self.notifications,
            &self.state,
        );
        if result.is_err() && language == "zh-CN" {
            self.state
                .announce_once(&self.notifications, SpeechNotification::Unavailable);
        }
        result
    }

    pub fn cancel(&self) -> Result<(), SpeechError> {
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            return Ok(());
        }
        self.state.next_request();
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
