use zipeek_browser::recognition_workspace::RecognitionInputKind;

use std::rc::Rc;
use yew::Reducible;

use super::RecognitionHit;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InputKind {
    Empty,
    Drawing,
    Image,
    Mixed,
}

impl InputKind {
    pub fn from_browser(value: RecognitionInputKind) -> Self {
        use zipeek_browser::recognition_workspace::RecognitionInputKind as BrowserKind;
        match value {
            BrowserKind::Empty => Self::Empty,
            BrowserKind::Drawing => Self::Drawing,
            BrowserKind::Image => Self::Image,
            BrowserKind::Mixed => Self::Mixed,
        }
    }

    pub fn accepts_strokes(&self) -> bool {
        matches!(self, Self::Drawing)
    }

    pub fn has_input(&self) -> bool {
        !matches!(self, Self::Empty)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecognitionEngine {
    Strokes,
    Ai,
}

#[derive(Clone, PartialEq, Debug)]
pub struct RecognitionFailure {
    pub engine: Option<RecognitionEngine>,
    pub title: String,
    pub detail: String,
}

impl RecognitionFailure {
    fn new(engine: Option<RecognitionEngine>, detail: String) -> Self {
        let title = match engine {
            Some(RecognitionEngine::Strokes) => "Stroke recognition failed",
            Some(RecognitionEngine::Ai) => "AI recognition failed",
            None => "Drawing workspace unavailable",
        };
        Self {
            engine,
            title: title.to_owned(),
            detail,
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct RecognitionState {
    pub(super) input: InputKind,
    pub(super) can_undo: bool,
    pub(super) busy: bool,
    pub(super) error: Option<RecognitionFailure>,
    pub(super) active_engine: Option<RecognitionEngine>,
    pub(super) last_engine: Option<RecognitionEngine>,
    pub(super) results: Vec<RecognitionHit>,
    pub(super) generation: u64,
}

impl Default for RecognitionState {
    fn default() -> Self {
        Self {
            input: InputKind::Empty,
            can_undo: false,
            busy: false,
            error: None,
            active_engine: None,
            last_engine: None,
            results: Vec::new(),
            generation: 0,
        }
    }
}

pub enum RecognitionAction {
    InputChanged {
        input: InputKind,
        can_undo: bool,
    },
    InputFailed(String),
    Begin(RecognitionEngine),
    Completed {
        generation: u64,
        hits: Vec<RecognitionHit>,
    },
    Failed {
        generation: u64,
        reason: String,
    },
}

impl Reducible for RecognitionState {
    type Action = RecognitionAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            RecognitionAction::InputChanged { input, can_undo } => {
                next.generation = next.generation.wrapping_add(1);
                next.input = input;
                next.can_undo = can_undo;
                next.busy = false;
                next.active_engine = None;
                next.last_engine = None;
                next.error = None;
                next.results.clear();
            }
            RecognitionAction::InputFailed(reason) => {
                next.generation = next.generation.wrapping_add(1);
                next.busy = false;
                next.active_engine = None;
                next.last_engine = None;
                next.error = Some(RecognitionFailure::new(None, reason));
                next.results.clear();
            }
            RecognitionAction::Begin(engine) => {
                if next.busy
                    || !next.input.has_input()
                    || (engine == RecognitionEngine::Strokes && !next.input.accepts_strokes())
                {
                    return self;
                }
                next.generation = next.generation.wrapping_add(1);
                next.busy = true;
                next.active_engine = Some(engine);
                next.last_engine = Some(engine);
                next.error = None;
                next.results.clear();
            }
            RecognitionAction::Completed { generation, hits } => {
                if generation != next.generation || !next.busy {
                    return self;
                }
                next.busy = false;
                next.active_engine = None;
                next.results = hits;
            }
            RecognitionAction::Failed { generation, reason } => {
                if generation != next.generation || !next.busy {
                    return self;
                }
                next.busy = false;
                next.error = Some(RecognitionFailure::new(next.active_engine.take(), reason));
            }
        }
        Rc::new(next)
    }
}
