use wasm_bindgen_futures::spawn_local;

use std::{cell::{Cell, RefCell}, fmt, rc::{Rc, Weak}};

use crate::{
    services::{
        notifications::{SpeechNotification, SpeechNotifications},
        performance_clock::PerformanceClock,
    },
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::{JsCast, JsValue, prelude::Closure};
use web_sys::{SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, Window};
use zipeek_browser::local_speech;

#[derive(Clone, Debug)]
pub(crate) enum SpeechError {
    InvalidText,
    BrowserUnavailable,
    Browser(JsValue),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidText => formatter.write_str("No valid Mandarin text to pronounce"),
            Self::BrowserUnavailable => formatter.write_str("Browser speech synthesis is unavailable"),
            Self::Browser(error) => write!(formatter, "Browser speech synthesis failed: {error:?}"),
        }
    }
}

impl From<JsValue> for SpeechError {
    fn from(error: JsValue) -> Self {
        Self::Browser(error)
    }
}

struct BrowserSpeechSession {
    utterance: SpeechSynthesisUtterance,
    _onstart: Closure<dyn FnMut(web_sys::Event)>,
    _onerror: Closure<dyn FnMut(web_sys::Event)>,
}

#[derive(Default)]
struct SpeechState {
    retry_after_ms: Cell<f64>,
    request_id: Cell<u64>,
    fallback_notified: Cell<bool>,
    unavailable_notified: Cell<bool>,
    browser_session: RefCell<Option<BrowserSpeechSession>>,
}

impl SpeechState {
    fn next_request(&self) -> u64 {
        let next = self.request_id.get().wrapping_add(1);
        self.request_id.set(next);
        next
    }

    fn is_current(&self, request_id: u64) -> bool {
        self.request_id.get() == request_id
    }

    fn announce_once(&self, notifications: &SpeechNotifications, notification: SpeechNotification) {
        let flag = match notification {
            SpeechNotification::BrowserFallback => &self.fallback_notified,
            SpeechNotification::Unavailable => &self.unavailable_notified,
        };
        if !flag.replace(true) {
            notifications.publish(notification);
        }
    }

    fn clear_browser_session(&self) {
        if let Some(active) = self.browser_session.borrow_mut().take() {
            active.utterance.set_onstart(None);
            active.utterance.set_onerror(None);
        }
    }
}

fn browser_speak(
    synthesis: &SpeechSynthesis,
    text: &str,
    language: &str,
    request_id: u64,
    native_fallback: bool,
    notifications: &SpeechNotifications,
    state: &Rc<SpeechState>,
) -> Result<(), SpeechError> {
    let voices = synthesis
        .get_voices()
        .iter()
        .filter_map(|voice| voice.dyn_into::<SpeechSynthesisVoice>().ok())
        .collect::<Vec<_>>();
    let matching = voices
        .iter()
        .find(|voice| voice.lang().eq_ignore_ascii_case(language))
        .or_else(|| {
            voices.iter().find(|voice| {
                language.starts_with("zh") && voice.lang().to_ascii_lowercase().starts_with("zh")
            })
        });
    let utterance = SpeechSynthesisUtterance::new_with_text(text)?;
    utterance.set_lang(language);
    if let Some(voice) = matching {
        utterance.set_voice(Some(voice));
    }

    let started_notifications = notifications.clone();
    let started_state = Rc::downgrade(state);
    let onstart = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        if let Some(state) = started_state.upgrade() {
            if native_fallback && state.is_current(request_id) {
                state.announce_once(&started_notifications, SpeechNotification::BrowserFallback);
            }
        }
    });
    let failed_notifications = notifications.clone();
    let failed_state: Weak<SpeechState> = Rc::downgrade(state);
    let notify_failure = language.starts_with("zh");
    let onerror = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        if let Some(state) = failed_state.upgrade() {
            if notify_failure && state.is_current(request_id) {
                log::warn!("Browser Mandarin speech synthesis failed to play");
                state.announce_once(&failed_notifications, SpeechNotification::Unavailable);
            }
        }
    });
    utterance.set_onstart(Some(onstart.as_ref().unchecked_ref()));
    utterance.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    state.clear_browser_session();
    synthesis.cancel();
    *state.browser_session.borrow_mut() = Some(BrowserSpeechSession {
        utterance: utterance.clone(),
        _onstart: onstart,
        _onerror: onerror,
    });
    synthesis.speak(&utterance);
    Ok(())
}

pub(crate) const E2E_SETTINGS_KEY: &str = "zipeek.e2e.settings.v1";
pub(crate) const E2E_SPEECH_EVENTS_KEY: &str = "zipeek.e2e.speech.events.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SpeechMode {
    #[default]
    Browser,
    Silent,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct E2eSettings {
    speech: Option<String>,
}

pub(crate) fn speech_mode(settings: Option<&str>, e2e_build: bool) -> SpeechMode {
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
pub(crate) struct SpeechService {
    window: Window,
    synthesis: Option<SpeechSynthesis>,
    clock: PerformanceClock,
    mode: SpeechMode,
    notifications: SpeechNotifications,
    state: Rc<SpeechState>,
}

impl fmt::Debug for SpeechService {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("SpeechService").field("mode", &self.mode).finish_non_exhaustive()
    }
}

impl SpeechService {
    pub(crate) fn new(
        window: Window,
        clock: PerformanceClock,
        mode: SpeechMode,
        notifications: SpeechNotifications,
    ) -> Self {
        let synthesis = window.speech_synthesis().ok();
        Self {
            window,
            synthesis,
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

    pub(crate) fn speak_mandarin(&self, hanzi: &str) -> Result<(), SpeechError> {
        self.speak(hanzi, "zh-CN")
    }

    pub(crate) fn speak(&self, text: &str, language: &str) -> Result<(), SpeechError> {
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
        if language == "zh-CN" && local_speech::enabled() {
            if self.clock.now_ms() >= self.state.retry_after_ms.get() {
                self.state.clear_browser_session();
                if let Some(synthesis) = &self.synthesis {
                    synthesis.cancel();
                }
                let text = text.to_owned();
                let synthesis = self.synthesis.clone();
                let notifications = self.notifications.clone();
                let state = self.state.clone();
                let clock = self.clock.clone();
                spawn_local(async move {
                    let result = local_speech::play(&text).await;
                    if !state.is_current(request_id) {
                        return;
                    }
                    match result {
                        Ok(_) => state.retry_after_ms.set(0.0),
                        Err(error) => {
                            log::warn!("Local Mandarin playback failed: {error:?}");
                            state.retry_after_ms.set(clock.now_ms() + 60_000.0);
                            let result = synthesis.as_ref().ok_or(SpeechError::BrowserUnavailable)
                                .and_then(|synthesis| browser_speak(
                                    synthesis,
                                    &text,
                                    "zh-CN",
                                    request_id,
                                    true,
                                    &notifications,
                                    &state,
                                ));
                            if let Err(error) = result {
                                log::warn!("Browser Mandarin fallback unavailable: {error}");
                                state.announce_once(&notifications, SpeechNotification::Unavailable);
                            }
                        }
                    }
                });
                return Ok(());
            }
        }
        local_speech::cancel();
        let result = self.synthesis.as_ref().ok_or(SpeechError::BrowserUnavailable)
            .and_then(|synthesis| browser_speak(
                synthesis,
                text,
                language,
                request_id,
                language == "zh-CN" && local_speech::enabled(),
                &self.notifications,
                &self.state,
            ));
        if result.is_err() && language == "zh-CN" {
            self.state.announce_once(&self.notifications, SpeechNotification::Unavailable);
        }
        result
    }

    pub(crate) fn cancel(&self) -> Result<(), SpeechError> {
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            return Ok(());
        }
        self.state.next_request();
        local_speech::cancel();
        self.state.clear_browser_session();
        self.synthesis.as_ref().ok_or(SpeechError::BrowserUnavailable)?.cancel();
        Ok(())
    }
}

impl PartialEq for SpeechService {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.state, &other.state)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_mode_requires_e2e_build_and_explicit_valid_settings() {
        let settings = r#"{"speech":"silent"}"#;
        assert_eq!(speech_mode(Some(settings), false), SpeechMode::Browser);
        assert_eq!(speech_mode(Some(settings), true), SpeechMode::Silent);
        assert_eq!(speech_mode(None, true), SpeechMode::Browser);
        assert_eq!(speech_mode(Some("null"), true), SpeechMode::Browser);
        assert_eq!(
            speech_mode(Some(r#"{"speech":"invalid"}"#), true),
            SpeechMode::Browser
        );
        assert_eq!(
            speech_mode(Some(r#"{"speech":"silent","other":true}"#), true),
            SpeechMode::Browser
        );
    }
}
