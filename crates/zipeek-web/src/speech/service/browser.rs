use std::{
    cell::RefCell,
    rc::{Rc, Weak},
};

use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{Event, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, Window};

use super::{SpeechError, state::SpeechState};
use crate::shared::notifications::SpeechNotification;
use crate::shared::notifications::SpeechNotifications;

struct BrowserSpeechSession {
    utterance: SpeechSynthesisUtterance,
    _onstart: Closure<dyn FnMut(Event)>,
    _onerror: Closure<dyn FnMut(Event)>,
}

fn clear_browser_session(session: &Rc<RefCell<Option<BrowserSpeechSession>>>) {
    if let Some(active) = session.borrow_mut().take() {
        active.utterance.set_onstart(None);
        active.utterance.set_onerror(None);
    }
}

#[derive(Clone)]
pub struct BrowserSpeechService {
    synthesis: Option<SpeechSynthesis>,
    session: Rc<RefCell<Option<BrowserSpeechSession>>>,
}

impl BrowserSpeechService {
    pub(super) fn new(window: &Window) -> Self {
        Self {
            synthesis: window.speech_synthesis().ok(),
            session: Rc::new(RefCell::new(None)),
        }
    }

    pub fn cancel(&self) {
        clear_browser_session(&self.session);
        if let Some(synthesis) = &self.synthesis {
            synthesis.cancel();
        }
    }

    pub fn speak(
        &self,
        text: &str,
        language: &str,
        request_id: u64,
        native_fallback: bool,
        notifications: &SpeechNotifications,
        state: &Rc<SpeechState>,
    ) -> Result<(), SpeechError> {
        let synthesis = self
            .synthesis
            .as_ref()
            .ok_or(SpeechError::BrowserUnavailable)?;
        browser_speak(
            synthesis,
            &self.session,
            text,
            language,
            request_id,
            native_fallback,
            notifications,
            state,
        )
    }
}

fn browser_speak(
    synthesis: &SpeechSynthesis,
    session: &Rc<RefCell<Option<BrowserSpeechSession>>>,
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
    let onstart = Closure::<dyn FnMut(Event)>::new(move |_| {
        if let Some(state) = started_state.upgrade() {
            if native_fallback && state.is_current(request_id) {
                state.announce_once(&started_notifications, SpeechNotification::BrowserFallback);
            }
        }
    });
    let failed_notifications = notifications.clone();
    let failed_state: Weak<SpeechState> = Rc::downgrade(state);
    let notify_failure = language.starts_with("zh");
    let onerror = Closure::<dyn FnMut(Event)>::new(move |_| {
        if let Some(state) = failed_state.upgrade() {
            if notify_failure && state.is_current(request_id) {
                log::warn!("Browser Mandarin speech synthesis failed to play");
                state.announce_once(&failed_notifications, SpeechNotification::Unavailable);
            }
        }
    });
    utterance.set_onstart(Some(onstart.as_ref().unchecked_ref()));
    utterance.set_onerror(Some(onerror.as_ref().unchecked_ref()));
    clear_browser_session(session);
    synthesis.cancel();
    *session.borrow_mut() = Some(BrowserSpeechSession {
        utterance: utterance.clone(),
        _onstart: onstart,
        _onerror: onerror,
    });
    synthesis.speak(&utterance);
    Ok(())
}
