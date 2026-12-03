use crate::practice::options::StrokeAssistance;
use std::rc::Rc;
use yew::Reducible;
use zipeek_hanzi_writing::{InkCapture, MatchConfig, Point, StrokeOutcome, StrokeRejection};

use super::stroke_loading::StrokeStudy;
use super::targets::TARGETS;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AttemptFeedback {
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
pub(super) struct WritingState {
    pub character: String,
    pub target: usize,
    pub guide: bool,
    pub feedback: Option<AttemptFeedback>,
    pub replay_epoch: Option<u64>,
    pub replay_counter: u64,
    pub rejection_count: usize,
    pub assistance: StrokeAssistance,
    pub assist_epoch: Option<u64>,
    pub assist_index: Option<usize>,
    pub ink: InkCapture,
    pub study: Option<Result<StrokeStudy, String>>,
}

impl Default for WritingState {
    fn default() -> Self {
        Self {
            character: String::new(),
            target: 0,
            guide: true,
            feedback: None,
            replay_epoch: None,
            replay_counter: 0,
            rejection_count: 0,
            assistance: StrokeAssistance::AfterThree,
            assist_epoch: None,
            assist_index: None,
            ink: InkCapture::new(),
            study: None,
        }
    }
}

pub(super) enum WritingAction {
    Select {
        target: usize,
        character: String,
    },
    Loading {
        character: String,
    },
    Load {
        character: String,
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
    AssistFinished {
        epoch: u64,
    },
    Replay,
    ReplayFinished {
        epoch: u64,
    },
}

impl WritingState {
    fn clear_transient_writing(&mut self) {
        self.ink.clear();
        self.feedback = None;
        self.rejection_count = 0;
        self.assist_epoch = None;
        self.assist_index = None;
        self.replay_epoch = None;
    }
}

impl Reducible for WritingState {
    type Action = WritingAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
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
            }
            WritingAction::Loading { character } => {
                if state.character != character {
                    return self;
                }
                state.clear_transient_writing();
                state.study = None;
            }
            WritingAction::Load { character, result } => {
                if state.character != character {
                    return self;
                }
                state.clear_transient_writing();
                state.study = Some(result);
            }
            WritingAction::Begin { pointer, point } => {
                if !state.ready() || state.ink.begin(pointer, point).is_err() {
                    return self;
                }
                state.feedback = None;
                state.replay_epoch = None;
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
                            StrokeOutcome::Accepted { .. } if study.session.is_complete() => {
                                state.rejection_count = 0;
                                AttemptFeedback::Complete
                            }
                            StrokeOutcome::Accepted { .. } => {
                                state.rejection_count = 0;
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
                                    state.assist_epoch = Some(state.replay_counter);
                                    state.assist_index = Some(study.session.completed());
                                    state.replay_epoch = None;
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
                state.clear_transient_writing();
                if let Some(Ok(study)) = &mut state.study {
                    study.session.undo();
                }
            }
            WritingAction::Clear => {
                state.clear_transient_writing();
                if let Some(Ok(study)) = &mut state.study {
                    study.session.reset();
                }
            }
            WritingAction::ToggleGuide => state.guide = !state.guide,
            WritingAction::ConfigureAssistance(assistance) => state.assistance = assistance,
            WritingAction::AssistFinished { epoch } => {
                if state.assist_epoch != Some(epoch) {
                    return self;
                }
                state.assist_epoch = None;
                state.assist_index = None;
                state.rejection_count = 0;
                if let Some(Ok(study)) = &mut state.study {
                    if study.session.assist_next() {
                        state.feedback = Some(if study.session.is_complete() {
                            AttemptFeedback::Complete
                        } else {
                            AttemptFeedback::Assisted
                        });
                    }
                }
            }
            WritingAction::Replay => {
                if !matches!(&state.study, Some(Ok(_)))
                    || state.ink.is_drawing()
                    || state.assist_epoch.is_some()
                {
                    return self;
                }
                state.replay_counter = state.replay_counter.wrapping_add(1);
                state.replay_epoch = Some(state.replay_counter);
            }
            WritingAction::ReplayFinished { epoch } => {
                if state.replay_epoch != Some(epoch) {
                    return self;
                }
                state.replay_epoch = None;
            }
        }
        Rc::new(state)
    }
}

impl WritingState {
    pub fn ready(&self) -> bool {
        self.assist_epoch.is_none()
            && matches!(&self.study, Some(Ok(study)) if !study.session.is_complete())
    }
}

