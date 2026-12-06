use crate::practice::StrokeAssistance;
use std::rc::Rc;
use yew::Reducible;
use zipeek_hanzi_writing::{InkCapture, MatchConfig, Point, StrokeOutcome, StrokeRejection};

use super::animation::{AnimationCompletion, WritingAnimation};
use super::stroke_loading::StrokeStudy;
use super::targets::TARGETS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AttemptFeedback {
    Accepted,
    Rejected(StrokeRejection),
    Complete,
    Assisting,
    Assisted,
}

impl AttemptFeedback {
    pub fn label(self) -> &'static str {
        match self {
            Self::Accepted => "Stroke accepted",
            Self::Rejected(reason) => reason.message(),
            Self::Complete => "Character complete",
            Self::Assisting => "Showing the correct stroke, then continuing automatically",
            Self::Assisted => "Stroke demonstrated and completed with assistance",
        }
    }

    pub fn kind(self) -> &'static str {
        match self {
            Self::Accepted => "accepted",
            Self::Rejected(_) => "rejected",
            Self::Complete => "complete",
            Self::Assisting => "assisting",
            Self::Assisted => "assisted",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct WritingState {
    pub character: String,
    pub target: usize,
    pub guide: bool,
    pub feedback: Option<AttemptFeedback>,
    pub animation: WritingAnimation,
    pub watch_count: usize,
    pub replay_counter: u64,
    pub rejection_count: usize,
    pub assistance: StrokeAssistance,
    pub ink: InkCapture,
    pub study: Option<Result<StrokeStudy, String>>,
    reference_request: Option<u64>,
    lock_completed: bool,
}

impl Default for WritingState {
    fn default() -> Self {
        Self {
            character: String::new(),
            target: 0,
            guide: true,
            feedback: None,
            animation: WritingAnimation::Idle,
            watch_count: 0,
            replay_counter: 0,
            rejection_count: 0,
            assistance: StrokeAssistance::AfterThree,
            ink: InkCapture::new(),
            study: None,
            reference_request: None,
            lock_completed: false,
        }
    }
}

pub enum WritingAction {
    Select {
        target: usize,
        character: String,
    },
    Loading {
        character: String,
        request: u64,
    },
    Load {
        character: String,
        request: u64,
        result: Result<StrokeStudy, String>,
    },
    Begin {
        pointer: i64,
        point: Point,
    },
    Move {
        pointer: i64,
        point: Point,
    },
    Finish {
        pointer: i64,
        point: Option<Point>,
    },
    Cancel {
        pointer: i64,
    },
    Undo,
    Clear,
    ToggleGuide,
    ConfigureAssistance(StrokeAssistance),
    Replay,
    AnimationFinished(AnimationCompletion),
}

impl WritingState {
    pub fn hosted(lock_completed: bool) -> Self {
        Self {
            lock_completed,
            ..Self::default()
        }
    }

    fn clear_transient_writing(&mut self) {
        self.ink.clear();
        self.feedback = None;
        self.rejection_count = 0;
        self.animation = WritingAnimation::Idle;
    }
}

impl Reducible for WritingState {
    type Action = WritingAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        if self.lock_completed
            && matches!(&self.study, Some(Ok(study)) if study.session.is_complete())
            && matches!(
                &action,
                WritingAction::Undo
                    | WritingAction::Clear
                    | WritingAction::Replay
                    | WritingAction::ToggleGuide
            )
        {
            return self;
        }
        let mut state = (*self).clone();
        match action {
            WritingAction::Select { target, character } => {
                if target >= TARGETS.len()
                    || (state.target == target && state.character == character)
                {
                    return self;
                }
                state.target = target;
                state.character = character;
                state.clear_transient_writing();
                state.study = None;
                state.reference_request = None;
            }
            WritingAction::Loading { character, request } => {
                if state.character != character {
                    return self;
                }
                state.clear_transient_writing();
                state.study = None;
                state.reference_request = Some(request);
            }
            WritingAction::Load {
                character,
                request,
                result,
            } => {
                if state.character != character || state.reference_request != Some(request) {
                    return self;
                }
                state.clear_transient_writing();
                state.watch_count = 0;
                state.study = Some(result);
                state.reference_request = None;
            }
            WritingAction::Begin { pointer, point } => {
                if !state.ready() || state.ink.begin(pointer, point).is_err() {
                    return self;
                }
                state.feedback = None;
                state.animation = WritingAnimation::Idle;
            }
            WritingAction::Move { pointer, point } => {
                if !matches!(state.ink.append(pointer, point), Ok(true)) {
                    return self;
                }
            }
            WritingAction::Finish { pointer, point } => {
                if let Some(point) = point {
                    let _ = state.ink.append(pointer, point);
                }
                if state.ink.finish(pointer).is_err() {
                    return self;
                }
                if let (Some(Ok(study)), Some(stroke)) =
                    (&mut state.study, state.ink.strokes().last())
                {
                    state.feedback =
                        Some(match study.session.apply(stroke, MatchConfig::default()) {
                            StrokeOutcome::Accepted { completed, .. } => {
                                state.rejection_count = 0;
                                state.replay_counter = state.replay_counter.wrapping_add(1);
                                state.animation = WritingAnimation::Accepting {
                                    epoch: state.replay_counter,
                                    index: completed - 1,
                                    ink: stroke.clone(),
                                };
                                AttemptFeedback::Accepted
                            }
                            StrokeOutcome::Rejected(reason) => {
                                state.rejection_count = state.rejection_count.saturating_add(1);
                                if state
                                    .assistance
                                    .threshold()
                                    .is_some_and(|threshold| state.rejection_count >= threshold)
                                {
                                    state.replay_counter = state.replay_counter.wrapping_add(1);
                                    state.animation = WritingAnimation::Assisting {
                                        epoch: state.replay_counter,
                                        index: study.session.completed(),
                                    };
                                    AttemptFeedback::Assisting
                                } else {
                                    AttemptFeedback::Rejected(reason)
                                }
                            }
                            StrokeOutcome::Complete => AttemptFeedback::Complete,
                        });
                }
                state.ink.clear();
            }
            WritingAction::Cancel { pointer } => {
                if state.ink.cancel(pointer).is_err() {
                    return self;
                }
            }
            WritingAction::Undo => {
                if !state.animation.is_idle() || state.ink.is_drawing() {
                    return self;
                }
                state.clear_transient_writing();
                if let Some(Ok(study)) = &mut state.study {
                    study.session.undo();
                }
            }
            WritingAction::Clear => {
                state.clear_transient_writing();
                if let Some(Ok(study)) = &mut state.study {
                    if state.lock_completed {
                        study.session.reset_preserving_mistakes();
                    } else {
                        study.session.reset();
                        state.watch_count = 0;
                    }
                }
            }
            WritingAction::ToggleGuide => state.guide = !state.guide,
            WritingAction::ConfigureAssistance(assistance) => state.assistance = assistance,
            WritingAction::Replay => {
                let Some(Ok(study)) = &state.study else {
                    return self;
                };
                if state.ink.is_drawing() || !state.animation.is_idle() {
                    return self;
                }
                let start = if study.session.is_complete() {
                    0
                } else {
                    study.session.completed()
                };
                state.replay_counter = state.replay_counter.wrapping_add(1);
                state.animation = WritingAnimation::Demonstrating {
                    epoch: state.replay_counter,
                    start,
                };
                state.watch_count = state.watch_count.saturating_add(1);
            }
            WritingAction::AnimationFinished(completion) => match (&state.animation, completion) {
                (
                    WritingAnimation::Assisting {
                        epoch: active,
                        index,
                    },
                    AnimationCompletion::Assisting(epoch),
                ) if *active == epoch => {
                    let index = *index;
                    let Some(Ok(study)) = &mut state.study else {
                        return self;
                    };
                    if study.session.completed() != index {
                        return self;
                    }
                    state.animation = WritingAnimation::Idle;
                    state.rejection_count = 0;
                    if study.session.assist_next() {
                        state.feedback = Some(if study.session.is_complete() {
                            AttemptFeedback::Complete
                        } else {
                            AttemptFeedback::Assisted
                        });
                    }
                }
                (
                    WritingAnimation::Accepting { epoch: active, .. },
                    AnimationCompletion::Accepting(epoch),
                ) if *active == epoch => {
                    state.animation = WritingAnimation::Idle;
                    if matches!(&state.study, Some(Ok(study)) if study.session.is_complete()) {
                        state.feedback = Some(AttemptFeedback::Complete);
                    }
                }
                (
                    WritingAnimation::Demonstrating {
                        epoch: active,
                        start,
                    },
                    AnimationCompletion::Demonstrating(epoch),
                ) if *active == epoch => {
                    state.animation = WritingAnimation::FadingDemo {
                        epoch,
                        start: *start,
                    };
                }
                (
                    WritingAnimation::FadingDemo { epoch: active, .. },
                    AnimationCompletion::FadingDemo(epoch),
                ) if *active == epoch => {
                    state.animation = WritingAnimation::Idle;
                }
                _ => return self,
            },
        }
        Rc::new(state)
    }
}

impl WritingState {
    pub fn ready(&self) -> bool {
        self.animation.permits_drawing()
            && matches!(&self.study, Some(Ok(study)) if !study.session.is_complete())
    }
}
