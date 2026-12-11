use std::rc::Rc;

use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech::{
    MatchingAudio, MatchingPlayback, MatchingPlaybackStatus, play_matching_audio,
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
        playback: MatchingPlayback,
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

    fn playing(self) -> Option<(u64, MatchingPlayback)> {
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
        playback: Option<MatchingPlayback>,
    },
    Status {
        generation: u64,
        status: MatchingPlaybackStatus,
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
                MatchingPlaybackStatus::Playing(fraction) if fraction.is_finite() => {
                    let progress = (fraction.clamp(0.0, 1.0) * 100.0).round() / 100.0;
                    Self::Playing {
                        id,
                        generation,
                        playback,
                        progress,
                    }
                }
                MatchingPlaybackStatus::Finished => Self::Finished { id },
                MatchingPlaybackStatus::Interrupted => Self::Idle,
                _ => return self,
            },
            _ => return self,
        };
        Rc::new(next)
    }
}

pub struct QuizPlayback {
    pub state: QuizPlaybackState,
    pub play: Callback<(i32, MatchingAudio)>,
}

#[hook]
pub fn use_quiz_playback(round: QuizRound) -> QuizPlayback {
    let state = use_reducer_eq(QuizPlaybackState::default);
    let scope = use_request_scope();
    let owned = use_mut_ref(|| None::<MatchingPlayback>);
    {
        let owned = owned.clone();
        let scope = scope.clone();
        let state = state.clone();
        use_effect_with(round, move |_| {
            state.dispatch(PlaybackAction::Reset);
            move || {
                scope.invalidate();
                if let Some(playback) = owned.borrow_mut().take() {
                    playback.stop();
                }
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
        Callback::from(move |(id, audio): (i32, MatchingAudio)| {
            let ticket = scope.begin();
            if !ticket.is_current() {
                return;
            }
            let generation = ticket.id();
            state.dispatch(PlaybackAction::Start { id, generation });
            let state = state.clone();
            let owned = owned.clone();
            spawn_local(async move {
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
                    *owned.borrow_mut() = playback;
                    state.dispatch(PlaybackAction::Started {
                        generation,
                        playback,
                    });
                } else if let Some(playback) = playback {
                    playback.stop();
                }
            });
        })
    };
    QuizPlayback {
        state: *state,
        play,
    }
}
