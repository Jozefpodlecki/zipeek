use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use wasm_bindgen::{JsCast, prelude::Closure};
use web_sys::{Event, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, Window};

use super::{
    SpeechError,
    state::{PlaybackTicket, SpeechState},
};
use zipeek_application::notifications::SpeechNotification;
use zipeek_application::notifications::SpeechNotifications;
use zipeek_application::speech::{NoSpeechProvider, SpeechOperation};

struct BrowserSpeechSession {
    utterance: SpeechSynthesisUtterance,
    _onstart: Closure<dyn FnMut(Event)>,
    _onend: Closure<dyn FnMut(Event)>,
    _onerror: Closure<dyn FnMut(Event)>,
}

fn clear_browser_session(session: &Rc<RefCell<Option<BrowserSpeechSession>>>) {
    if let Some(active) = session.borrow_mut().take() {
        active.utterance.set_onstart(None);
        active.utterance.set_onend(None);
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

    pub fn available(&self, language: &str) -> bool {
        self.synthesis.as_ref().is_some_and(|synthesis| {
            let voices = synthesis.get_voices();
            voices.length() == 0
                || voices
                    .iter()
                    .filter_map(|voice| voice.dyn_into::<SpeechSynthesisVoice>().ok())
                    .any(|voice| {
                        voice.lang().eq_ignore_ascii_case(language)
                            || (language.starts_with("zh")
                                && voice.lang().to_ascii_lowercase().starts_with("zh"))
                    })
        })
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
        let synthesis = self
            .synthesis
            .as_ref()
            .ok_or(SpeechError::BrowserUnavailable)?;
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
                    language.starts_with("zh")
                        && voice.lang().to_ascii_lowercase().starts_with("zh")
                })
            });
        let utterance = SpeechSynthesisUtterance::new_with_text(text)?;
        utterance.set_lang(language);
        if let Some(voice) = matching {
            utterance.set_voice(Some(voice));
        }

        let started = Rc::new(Cell::new(false));
        let start_flag = started.clone();
        let onstart = Closure::<dyn FnMut(Event)>::new(move |_| start_flag.set(true));
        let failed_notifications = notifications.clone();
        let failed_state: Weak<SpeechState> = Rc::downgrade(state);
        let notify_failure = language.starts_with("zh");
        let failed_session = Rc::downgrade(&self.session);
        let onerror = Closure::<dyn FnMut(Event)>::new(move |_| {
            if let Some(state) = failed_state.upgrade()
                && state.is_current(request_id)
            {
                if let Some(session) = failed_session.upgrade() {
                    clear_browser_session(&session);
                }
                if notify_failure {
                    log::warn!("Browser Mandarin speech synthesis failed to play");
                    if !started.get()
                        && let Some(fallback) = &fallback
                    {
                        fallback();
                        return;
                    }
                    state.announce_once(&failed_notifications, SpeechNotification::Unavailable);
                }
                state.complete_playback(request_id, Err(SpeechError::PlaybackFailed));
            }
        });
        let ended_session = Rc::downgrade(&self.session);
        let ended_state = Rc::downgrade(state);
        let onend = Closure::<dyn FnMut(Event)>::new(move |_| {
            if let Some(state) = ended_state.upgrade()
                && state.is_current(request_id)
            {
                if let Some(session) = ended_session.upgrade() {
                    clear_browser_session(&session);
                }
                state.complete_playback(request_id, Ok(()));
            }
        });
        utterance.set_onstart(Some(onstart.as_ref().unchecked_ref()));
        utterance.set_onend(Some(onend.as_ref().unchecked_ref()));
        utterance.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        clear_browser_session(&self.session);
        synthesis.cancel();
        *self.session.borrow_mut() = Some(BrowserSpeechSession {
            utterance: utterance.clone(),
            _onstart: onstart,
            _onend: onend,
            _onerror: onerror,
        });
        synthesis.speak(&utterance);
        Ok(())
    }
}
