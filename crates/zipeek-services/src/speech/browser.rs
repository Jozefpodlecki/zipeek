use std::rc::Rc;

use wasm_bindgen_futures::spawn_local;
use web_sys::Window;
use zipeek_application::notifications::*;
use zipeek_application::speech::*;
use zipeek_browser::speech::*;

use super::{SpeechError, state::*};

#[derive(Clone)]
pub struct BrowserSpeechService(BrowserSynthesis);

impl BrowserSpeechService {
    pub(super) fn new(window: &Window) -> Self {
        Self(BrowserSynthesis::new(window))
    }

    pub fn available(&self, language: &str) -> bool {
        self.0.available(language)
    }

    pub fn cancel(&self) {
        self.0.cancel();
    }

    pub fn speak(
        &self,
        text: &str,
        language: &str,
        request_id: PlaybackTicket,
        fallback: Option<Rc<dyn Fn()>>,
        notifications: &SpeechNotifications,
        state: &Rc<SpeechState>,
    ) -> Result<(), SpeechError> {
        if !self.available(language) {
            return Err(SpeechError::NoProvider(NoSpeechProvider(
                SpeechOperation::Playback,
            )));
        }
        let browser = self.0.clone();
        let text = text.to_owned();
        let language = language.to_owned();
        let state = Rc::downgrade(state);
        let notifications = notifications.clone();
        let notify_failure = language.starts_with("zh");
        spawn_local(async move {
            let sequence = match zipeek_browser::audio::reserve_playback().await {
                Ok(sequence) => sequence,
                Err(error) => {
                    if let Some(state) = state.upgrade() {
                        state.complete_playback(request_id, Err(SpeechError::Browser(error)));
                    }
                    return;
                }
            };
            if !state
                .upgrade()
                .is_some_and(|state| state.is_current(request_id))
            {
                return;
            }
            match zipeek_browser::audio::playback_is_current(sequence).await {
                Ok(true) => {}
                _ => return,
            }
            let completion = match browser.speak(&text, &language) {
                Ok(completion) => completion,
                Err(_) => {
                    if let Some(state) = state.upgrade() {
                        state.complete_playback(request_id, Err(SpeechError::BrowserUnavailable));
                    }
                    return;
                }
            };
            let cancellation = browser.current_playback();
            let _registration = zipeek_browser::audio::register_playback(sequence, move || {
                if let Some(cancellation) = &cancellation {
                    cancellation.cancel();
                }
            });
            let Ok(outcome) = completion.await else {
                if let Some(state) = state.upgrade() {
                    state.complete_playback(request_id, Err(SpeechError::Cancelled));
                }
                return;
            };
            let Some(state) = state.upgrade().filter(|state| state.is_current(request_id)) else {
                return;
            };
            match outcome {
                SynthesisOutcome::Completed => state.complete_playback(request_id, Ok(())),
                SynthesisOutcome::Failed { started } => {
                    if notify_failure {
                        log::warn!("Browser Mandarin speech synthesis failed to play");
                        if !started && let Some(fallback) = &fallback {
                            fallback();
                            return;
                        }
                        state.announce_once(&notifications, SpeechNotification::Unavailable);
                    }
                    state.complete_playback(request_id, Err(SpeechError::PlaybackFailed));
                }
            }
        });
        Ok(())
    }
}
