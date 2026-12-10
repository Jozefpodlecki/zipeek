use std::rc::Rc;

use wasm_bindgen_futures::spawn_local;
use web_sys::Window;
use zipeek_application::notifications::{SpeechNotification, SpeechNotifications};
use zipeek_application::speech::{NoSpeechProvider, SpeechOperation};
use zipeek_browser::speech::{BrowserSynthesis, SynthesisError, SynthesisOutcome};

use super::{
    SpeechError,
    state::{PlaybackTicket, SpeechState},
};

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
            return Err(SpeechError::NoProvider(NoSpeechProvider(SpeechOperation::Playback)));
        }
        let completion = self.0.speak(text, language).map_err(|error| match error {
            SynthesisError::Unavailable => SpeechError::BrowserUnavailable,
            SynthesisError::Creation(error) => SpeechError::Browser(error),
        })?;
        let state = Rc::downgrade(state);
        let notifications = notifications.clone();
        let notify_failure = language.starts_with("zh");
        spawn_local(async move {
            let Ok(outcome) = completion.await else {
                // Explicit cancellation is settled by the application's playback ticket.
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
