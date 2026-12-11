use std::{cell::RefCell, rc::Rc};

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech::{self, MatchingAudio};
use zipeek_exercises::local_quiz::QuizRound;

use crate::{shared::request_lifecycle::use_request_scope, speech::use_speech_service};

#[derive(Clone, PartialEq)]
enum PreparationState {
    Preparing {
        completed: usize,
    },
    Ready(Vec<MatchingAudio>),
    Failed {
        message: String,
        word: Option<(usize, String)>,
    },
}

#[derive(Clone, PartialEq)]
pub struct AudioPreparation {
    pub prepared_audio: Option<Result<Vec<MatchingAudio>, String>>,
    pub progress: usize,
    pub failed_word: Option<(usize, String)>,
    pub retry: Callback<MouseEvent>,
}

#[hook]
pub fn use_quiz_audio(round: Rc<QuizRound>) -> AudioPreparation {
    let speech = use_speech_service();
    let scope = use_request_scope();
    let revision = use_state_eq(|| 0u32);
    let snapshot = use_state_eq(|| None);
    let key = (round.clone(), *revision);
    {
        let snapshot = snapshot.clone();
        let scope = scope.clone();
        use_effect_with(key.clone(), move |key| {
            let ticket = scope.begin();
            let (abort, registration) = AbortHandle::new_pair();
            let owned = Rc::new(RefCell::new(Vec::<MatchingAudio>::new()));
            let prepared = owned.clone();
            let key = key.clone();
            let words: Vec<_> = key.0.audio_words().into_iter().cloned().collect();
            let needs_audio = key.0.format.needs_audio();
            spawn_local(async move {
                let operation = async move {
                    if !ticket.is_current() {
                        return;
                    }
                    snapshot.set(Some((
                        key.clone(),
                        PreparationState::Preparing { completed: 0 },
                    )));
                    let mut failure = None;
                    if needs_audio {
                        if let Err(error) = speech.require_waveform().await {
                            failure = Some((error.to_string(), None));
                        } else {
                            for (index, word) in words.iter().enumerate() {
                                if !ticket.is_current() {
                                    return;
                                }
                                match local_speech::prepare_matching_audio(&word.hanzi).await {
                                    Ok(audio) => {
                                        if !ticket.is_current() {
                                            local_speech::dispose_matching_audio(&audio);
                                            return;
                                        }
                                        prepared.borrow_mut().push(audio);
                                        snapshot.set(Some((
                                            key.clone(),
                                            PreparationState::Preparing {
                                                completed: index + 1,
                                            },
                                        )));
                                    }
                                    Err(error) => {
                                        log::warn!("Quiz audio preparation failed: {error:?}");
                                        failure = Some((
                                            "Could not prepare this audio prompt. Check your speech service and try again.".to_owned(),
                                            Some((index + 1, word.hanzi.clone())),
                                        ));
                                        break;
                                    }
                                }
                            }
                        }
                    }
                    if ticket.complete() {
                        let state = match failure {
                            Some((message, word)) => PreparationState::Failed { message, word },
                            None => PreparationState::Ready(prepared.borrow().clone()),
                        };
                        snapshot.set(Some((key, state)));
                    }
                };
                let _ = Abortable::new(operation, registration).await;
            });
            move || {
                scope.invalidate();
                abort.abort();
                for audio in owned.borrow().iter() {
                    local_speech::dispose_matching_audio(audio);
                }
            }
        });
    }
    let state = snapshot
        .as_ref()
        .filter(|(identity, _)| identity == &key)
        .map(|(_, state)| state);
    let (prepared_audio, progress, failed_word) = match state {
        Some(PreparationState::Ready(audio)) => (Some(Ok(audio.clone())), audio.len(), None),
        Some(PreparationState::Failed { message, word }) => {
            (Some(Err(message.clone())), 0, word.clone())
        }
        Some(PreparationState::Preparing { completed }) => (None, *completed, None),
        None => (None, 0, None),
    };
    let retry = Callback::from(move |_: MouseEvent| revision.set(revision.wrapping_add(1)));
    AudioPreparation {
        prepared_audio,
        progress,
        failed_word,
        retry,
    }
}
