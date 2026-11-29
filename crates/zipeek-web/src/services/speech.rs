use std::cell::{Cell, RefCell};

use crate::services::notifications::{SpeechNotification, SpeechNotifications};

use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;

use zipeek_browser::local_speech;

use web_sys::{SpeechSynthesisUtterance, SpeechSynthesisVoice, Window};

thread_local! {
    static NATIVE_RETRY_AFTER_MS: Cell<f64> = const { Cell::new(0.0) };
    static SPEECH_REQUEST_ID: Cell<u64> = const { Cell::new(0) };
    static FALLBACK_NOTIFIED: Cell<bool> = const { Cell::new(false) };
    static UNAVAILABLE_NOTIFIED: Cell<bool> = const { Cell::new(false) };
    static BROWSER_SESSION: RefCell<Option<BrowserSpeechSession>> = const { RefCell::new(None) };
}

struct BrowserSpeechSession {
    _utterance: SpeechSynthesisUtterance,
    _onstart: Closure<dyn FnMut(web_sys::Event)>,
    _onerror: Closure<dyn FnMut(web_sys::Event)>,
}

fn announce_once(
    notifications: &SpeechNotifications,
    notification: SpeechNotification,
    notified: &'static std::thread::LocalKey<Cell<bool>>,
) {
    notified.with(|sent| {
        if !sent.replace(true) {
            notifications.publish(notification);
        }
    });
}

fn clear_browser_session() {
    BROWSER_SESSION.with(|session| {
        if let Some(active) = session.borrow_mut().take() {
            active._utterance.set_onstart(None);
            active._utterance.set_onerror(None);
        }
    });
}

fn browser_speak(
    window: &Window,
    text: &str,
    language: &str,
    request_id: u64,
    native_fallback: bool,
    notifications: &SpeechNotifications,
) -> Result<(), JsValue> {
    let synthesis = window.speech_synthesis()?;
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
    let onstart = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        if native_fallback && SPEECH_REQUEST_ID.with(|current| current.get() == request_id) {
            announce_once(
                &started_notifications,
                SpeechNotification::BrowserFallback,
                &FALLBACK_NOTIFIED,
            );
        }
    });
    let failed_notifications = notifications.clone();
    let notify_failure = language.starts_with("zh");
    let onerror = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
        if notify_failure && SPEECH_REQUEST_ID.with(|current| current.get() == request_id) {
            log::warn!("Browser Mandarin speech synthesis failed to play");
            announce_once(
                &failed_notifications,
                SpeechNotification::Unavailable,
                &UNAVAILABLE_NOTIFIED,
            );
        }
    });
    utterance.set_onstart(Some(onstart.as_ref().unchecked_ref()));
    utterance.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    clear_browser_session();
    synthesis.cancel();
    BROWSER_SESSION.with(|session| {
        *session.borrow_mut() = Some(BrowserSpeechSession {
            _utterance: utterance.clone(),
            _onstart: onstart,
            _onerror: onerror,
        });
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

#[derive(Clone, Debug)]
pub(crate) struct SpeechService {
    window: Window,
    mode: SpeechMode,
    notifications: SpeechNotifications,
}

impl SpeechService {
    pub(crate) fn new(
        window: Window,
        mode: SpeechMode,
        notifications: SpeechNotifications,
    ) -> Self {
        Self {
            window,
            mode,
            notifications,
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

    pub(crate) fn speak(&self, text: &str, language: &str) -> Result<(), wasm_bindgen::JsValue> {
        if text.trim().is_empty() || text.chars().count() > 128 {
            return Err(wasm_bindgen::JsValue::from_str(
                "No valid text to pronounce",
            ));
        }
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            self.record(SpeechEvent::Speak {
                text: text.to_owned(),
                language: language.to_owned(),
            });
            return Ok(());
        }
        let request_id = SPEECH_REQUEST_ID.with(|current| {
            let next = current.get().wrapping_add(1);
            current.set(next);
            next
        });
        if language == "zh-CN" && local_speech::enabled() {
            let retry_native =
                NATIVE_RETRY_AFTER_MS.with(|retry| js_sys::Date::now() >= retry.get());
            if retry_native {
                clear_browser_session();
                if let Ok(synthesis) = self.window.speech_synthesis() {
                    synthesis.cancel();
                }
                let text = text.to_owned();
                let window = self.window.clone();
                let notifications = self.notifications.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let result = local_speech::play(&text).await;
                    if !SPEECH_REQUEST_ID.with(|current| current.get() == request_id) {
                        return;
                    }
                    match result {
                        Ok(_) => {
                            NATIVE_RETRY_AFTER_MS.with(|retry| retry.set(0.0));
                        }
                        Err(error) => {
                            log::warn!("Local Mandarin playback failed: {error:?}");
                            NATIVE_RETRY_AFTER_MS
                                .with(|retry| retry.set(js_sys::Date::now() + 60_000.0));
                            match browser_speak(
                                &window,
                                &text,
                                "zh-CN",
                                request_id,
                                true,
                                &notifications,
                            ) {
                                Ok(()) => {}
                                Err(browser_error) => {
                                    log::warn!(
                                        "Browser Mandarin fallback unavailable: {browser_error:?}"
                                    );
                                    announce_once(
                                        &notifications,
                                        SpeechNotification::Unavailable,
                                        &UNAVAILABLE_NOTIFIED,
                                    );
                                }
                            }
                        }
                    }
                });
                return Ok(());
            }
        }
        local_speech::cancel();
        let result = browser_speak(
            &self.window,
            text,
            language,
            request_id,
            language == "zh-CN" && local_speech::enabled(),
            &self.notifications,
        );
        if result.is_err() && language == "zh-CN" {
            announce_once(
                &self.notifications,
                SpeechNotification::Unavailable,
                &UNAVAILABLE_NOTIFIED,
            );
        }
        result
    }

    pub(crate) fn cancel(&self) -> Result<(), wasm_bindgen::JsValue> {
        if self.mode == SpeechMode::Silent {
            self.record(SpeechEvent::Cancel);
            return Ok(());
        }
        SPEECH_REQUEST_ID.with(|current| current.set(current.get().wrapping_add(1)));
        local_speech::cancel();
        clear_browser_session();
        self.window.speech_synthesis()?.cancel();
        Ok(())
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

impl PartialEq for SpeechService {
    fn eq(&self, other: &Self) -> bool {
        self.mode == other.mode
            && self.window == other.window
            && self.notifications == other.notifications
    }
}
