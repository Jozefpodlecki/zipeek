use std::{
    cell::{Cell, RefCell},
    rc::{Rc, Weak},
};

use futures::channel::oneshot;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Event, SpeechSynthesis, SpeechSynthesisUtterance, SpeechSynthesisVoice, Window};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SynthesisOutcome {
    Completed,
    Failed { started: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub enum SynthesisError {
    Unavailable,
    Creation(JsValue),
}

struct ActiveUtterance {
    identity: Rc<()>,
    utterance: SpeechSynthesisUtterance,
    started: Rc<Cell<bool>>,
    completion: Option<oneshot::Sender<SynthesisOutcome>>,
    _on_start: Closure<dyn FnMut(Event)>,
    _on_end: Closure<dyn FnMut(Event)>,
    _on_error: Closure<dyn FnMut(Event)>,
}

impl Drop for ActiveUtterance {
    fn drop(&mut self) {
        self.utterance.set_onstart(None);
        self.utterance.set_onend(None);
        self.utterance.set_onerror(None);
    }
}

struct SynthesisState {
    synthesis: Option<SpeechSynthesis>,
    active: RefCell<Option<ActiveUtterance>>,
}

impl Drop for SynthesisState {
    fn drop(&mut self) {
        if let Some(active) = self.active.get_mut().take() {
            drop(active);
            if let Some(synthesis) = &self.synthesis {
                synthesis.cancel();
            }
        }
    }
}

#[derive(Clone)]
pub struct BrowserSynthesis(Rc<SynthesisState>);

pub struct BrowserSynthesisPlayback {
    state: Weak<SynthesisState>,
    identity: Rc<()>,
}

impl BrowserSynthesisPlayback {
    pub fn cancel(&self) {
        if let Some(state) = self.state.upgrade() {
            let current = state
                .active
                .borrow()
                .as_ref()
                .is_some_and(|active| Rc::ptr_eq(&active.identity, &self.identity));
            if current {
                state.active.borrow_mut().take();
                if let Some(synthesis) = &state.synthesis {
                    synthesis.cancel();
                }
            }
        }
    }
}

fn finish(state: &Weak<SynthesisState>, identity: &Rc<()>, succeeded: bool) {
    let Some(state) = state.upgrade() else {
        return;
    };
    let active = {
        let mut slot = state.active.borrow_mut();
        if slot
            .as_ref()
            .is_some_and(|active| Rc::ptr_eq(&active.identity, identity))
        {
            slot.take()
        } else {
            None
        }
    };
    if let Some(mut active) = active {
        let outcome = if succeeded {
            SynthesisOutcome::Completed
        } else {
            SynthesisOutcome::Failed {
                started: active.started.get(),
            }
        };
        let completion = active.completion.take();
        drop(active);
        if let Some(sender) = completion {
            let _ = sender.send(outcome);
        }
    }
}

fn matching_language(voice: &SpeechSynthesisVoice, language: &str) -> bool {
    voice.lang().eq_ignore_ascii_case(language)
        || (language.starts_with("zh") && voice.lang().to_ascii_lowercase().starts_with("zh"))
}

impl BrowserSynthesis {
    pub fn new(window: &Window) -> Self {
        Self(Rc::new(SynthesisState {
            synthesis: window.speech_synthesis().ok().filter(|synthesis| {
                let value: &JsValue = synthesis.as_ref();
                !value.is_null() && !value.is_undefined()
            }),
            active: RefCell::new(None),
        }))
    }

    pub fn available(&self, language: &str) -> bool {
        self.0.synthesis.as_ref().is_some_and(|synthesis| {
            let voices = synthesis.get_voices();
            voices.length() == 0
                || voices
                    .iter()
                    .filter_map(|voice| voice.dyn_into::<SpeechSynthesisVoice>().ok())
                    .any(|voice| matching_language(&voice, language))
        })
    }

    pub fn current_playback(&self) -> Option<BrowserSynthesisPlayback> {
        self.0
            .active
            .borrow()
            .as_ref()
            .map(|active| BrowserSynthesisPlayback {
                state: Rc::downgrade(&self.0),
                identity: active.identity.clone(),
            })
    }

    pub fn cancel(&self) {
        let previous = self.0.active.borrow_mut().take();
        drop(previous);
        if let Some(synthesis) = &self.0.synthesis {
            synthesis.cancel();
        }
    }

    pub fn speak(
        &self,
        text: &str,
        language: &str,
    ) -> Result<oneshot::Receiver<SynthesisOutcome>, SynthesisError> {
        let synthesis = self
            .0
            .synthesis
            .as_ref()
            .ok_or(SynthesisError::Unavailable)?;
        let voices = synthesis
            .get_voices()
            .iter()
            .filter_map(|voice| voice.dyn_into::<SpeechSynthesisVoice>().ok())
            .collect::<Vec<_>>();
        let matching = voices
            .iter()
            .find(|voice| voice.lang().eq_ignore_ascii_case(language))
            .or_else(|| {
                voices
                    .iter()
                    .find(|voice| matching_language(voice, language))
            });
        let utterance =
            SpeechSynthesisUtterance::new_with_text(text).map_err(SynthesisError::Creation)?;
        utterance.set_lang(language);
        if let Some(voice) = matching {
            utterance.set_voice(Some(voice));
        }

        let identity = Rc::new(());
        let started = Rc::new(Cell::new(false));
        let start_flag = started.clone();
        let on_start = Closure::<dyn FnMut(Event)>::new(move |_| start_flag.set(true));
        let terminal = |succeeded| {
            let state = Rc::downgrade(&self.0);
            let identity = identity.clone();
            Closure::<dyn FnMut(Event)>::new(move |_| finish(&state, &identity, succeeded))
        };
        let on_end = terminal(true);
        let on_error = terminal(false);
        let (sender, receiver) = oneshot::channel();
        utterance.set_onstart(Some(on_start.as_ref().unchecked_ref()));
        utterance.set_onend(Some(on_end.as_ref().unchecked_ref()));
        utterance.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        self.cancel();
        *self.0.active.borrow_mut() = Some(ActiveUtterance {
            identity,
            utterance: utterance.clone(),
            started,
            completion: Some(sender),
            _on_start: on_start,
            _on_end: on_end,
            _on_error: on_error,
        });
        synthesis.speak(&utterance);
        Ok(receiver)
    }
}
