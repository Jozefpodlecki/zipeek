use super::RecognitionHit;

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum InputKind {
    Empty,
    Drawing,
    Image,
    Mixed,
}

impl InputKind {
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
pub struct RecognitionWorkflow {
    pub input: InputKind,
    pub can_undo: bool,
    pub busy: bool,
    pub error: Option<RecognitionFailure>,
    pub active_engine: Option<RecognitionEngine>,
    pub last_engine: Option<RecognitionEngine>,
    pub results: Vec<RecognitionHit>,
    pub generation: u64,
}

impl Default for RecognitionWorkflow {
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

impl RecognitionWorkflow {
    pub fn apply(&mut self, action: RecognitionAction) -> bool {
        match action {
            RecognitionAction::InputChanged { input, can_undo } => {
                self.generation = self.generation.wrapping_add(1);
                self.input = input;
                self.can_undo = can_undo;
                self.busy = false;
                self.active_engine = None;
                self.last_engine = None;
                self.error = None;
                self.results.clear();
            }
            RecognitionAction::InputFailed(reason) => {
                self.generation = self.generation.wrapping_add(1);
                self.busy = false;
                self.active_engine = None;
                self.last_engine = None;
                self.error = Some(RecognitionFailure::new(None, reason));
                self.results.clear();
            }
            RecognitionAction::Begin(engine) => {
                if self.busy
                    || !self.input.has_input()
                    || (engine == RecognitionEngine::Strokes && !self.input.accepts_strokes())
                {
                    return false;
                }
                self.generation = self.generation.wrapping_add(1);
                self.busy = true;
                self.active_engine = Some(engine);
                self.last_engine = Some(engine);
                self.error = None;
                self.results.clear();
            }
            RecognitionAction::Completed { generation, hits } => {
                if generation != self.generation || !self.busy {
                    return false;
                }
                self.busy = false;
                self.active_engine = None;
                self.results = hits;
            }
            RecognitionAction::Failed { generation, reason } => {
                if generation != self.generation || !self.busy {
                    return false;
                }
                self.busy = false;
                self.error = Some(RecognitionFailure::new(self.active_engine.take(), reason));
            }
        }
        true
    }
}
