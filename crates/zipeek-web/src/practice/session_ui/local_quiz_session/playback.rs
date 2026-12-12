use std::rc::Rc;

use futures::future::{AbortHandle, Abortable};
use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech::{
    PreparedSpeechAudio, SpeechPlayback, SpeechPlaybackStatus, play_matching_audio,
};
use zipeek_exercises::local_quiz::QuizRound;

use crate::shared::request_lifecycle::use_request_scope;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum QuizPlaybackState {
    #[default]
    Idle,
    Starting {
        id: i32,
        generation: u64,
    },
    Playing {
        id: i32,
        generation: u64,
        playback: SpeechPlayback,
        progress: f64,
    },
    Finished {
        id: i32,
    },
    Failed,
}

impl QuizPlaybackState {
    pub fn active_id(self) -> Option<i32> {
        match self {
            Self::Starting { id, .. } | Self::Playing { id, .. } | Self::Finished { id } => {
                Some(id)
            }
            Self::Idle | Self::Failed => None,
        }
    }

    pub fn progress(self) -> f64 {
        match self {
            Self::Playing { progress, .. } => progress,
            Self::Finished { .. } => 1.0,
            _ => 0.0,
        }
    }

    pub fn failed(self) -> bool {
        matches!(self, Self::Failed)
    }

    fn playing(self) -> Option<(u64, SpeechPlayback)> {
        match self {
            Self::Playing {
                generation,
                playback,
                ..
            } => Some((generation, playback)),
            _ => None,
        }
    }
}

pub enum PlaybackAction {
    Reset,
    Start {
        id: i32,
        generation: u64,
    },
    Started {
        generation: u64,
        playback: Option<SpeechPlayback>,
    },
    Status {
        generation: u64,
        status: SpeechPlaybackStatus,
    },
}

impl Reducible for QuizPlaybackState {
    type Action = PlaybackAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let next = match (action, *self) {
            (PlaybackAction::Reset, _) => Self::Idle,
            (PlaybackAction::Start { id, generation }, _) => Self::Starting { id, generation },
            (
                PlaybackAction::Started {
                    generation,
                    playback,
                },
                Self::Starting {
                    id,
                    generation: active,
                },
            ) if generation == active => match playback {
                Some(playback) => Self::Playing {
                    id,
                    generation,
                    playback,
                    progress: 0.0,
                },
                None => Self::Failed,
            },
            (
                PlaybackAction::Status { generation, status },
                Self::Playing {
                    id,
                    generation: active,
                    playback,
                    ..
                },
            ) if generation == active => match status {
                SpeechPlaybackStatus::Playing(fraction) if fraction.is_finite() => {
                    let progress = (fraction.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                    Self::Playing {
                        id,
                        generation,
                        playback,
                        progress,
                    }
                }
                SpeechPlaybackStatus::Finished => Self::Finished { id },
                SpeechPlaybackStatus::Interrupted => Self::Idle,
                _ => return self,
            },
            _ => return self,
        };
        Rc::new(next)
    }
}

#[derive(Default)]
struct PlaybackResources {
    pending: Option<AbortHandle>,
    active: Option<SpeechPlayback>,
}

impl PlaybackResources {
    fn cancel(&mut self) {
        if let Some(pending) = self.pending.take() {
            pending.abort();
        }
        if let Some(playback) = self.active.take() {
            playback.stop();
        }
    }
}

impl Drop for PlaybackResources {
    fn drop(&mut self) {
        self.cancel();
    }
}

pub struct QuizPlayback {
    pub state: QuizPlaybackState,
    pub play: Callback<(i32, PreparedSpeechAudio)>,
}

#[hook]
pub fn use_quiz_playback(round: QuizRound) -> QuizPlayback {
    let state = use_reducer_eq(QuizPlaybackState::default);
    let scope = use_request_scope();
    let owned = use_mut_ref(PlaybackResources::default);
    {
        let owned = owned.clone();
        let scope = scope.clone();
        let state = state.clone();
        use_effect_with(round, move |_| {
            state.dispatch(PlaybackAction::Reset);
            move || {
                scope.invalidate();
                owned.borrow_mut().cancel();
            }
        });
    }
    {
        let state = state.clone();
        use_effect_with(state.playing(), move |playing| {
            let interval = playing.map(|(generation, playback)| {
                Interval::new(60, move || {
                    state.dispatch(PlaybackAction::Status {
                        generation,
                        status: playback.status(),
                    });
                })
            });
            move || drop(interval)
        });
    }
    let play = {
        let state = state.clone();
        Callback::from(move |(id, audio): (i32, PreparedSpeechAudio)| {
            let ticket = scope.begin();
            if !ticket.is_current() {
                return;
            }
            let generation = ticket.id();
            let (abort, registration) = AbortHandle::new_pair();
            {
                let mut resources = owned.borrow_mut();
                resources.cancel();
                resources.pending = Some(abort);
            }
            state.dispatch(PlaybackAction::Start { id, generation });
            let state = state.clone();
            let owned = owned.clone();
            spawn_local(async move {
                let operation = async move {
                    if !ticket.is_current() {
                        return;
                    }
                    let playback = match play_matching_audio(&audio).await {
                        Ok(playback) => Some(playback),
                        Err(error) => {
                            if ticket.is_current() {
                                log::warn!("Quiz playback failed: {error:?}");
                            }
                            None
                        }
                    };
                    if ticket.complete() {
                        {
                            let mut resources = owned.borrow_mut();
                            resources.pending = None;
                            resources.active = playback;
                        }
                        state.dispatch(PlaybackAction::Started {
                            generation,
                            playback,
                        });
                    } else if let Some(playback) = playback {
                        playback.stop();
                    }
                };
                let _ = Abortable::new(operation, registration).await;
            });
        })
    };
    QuizPlayback {
        state: *state,
        play,
    }
}
