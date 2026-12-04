use std::rc::Rc;

use yew::Reducible;
use zipeek_ai_protocol::Evaluation;
use zipeek_core::sentence_tiles::{TileMove, apply_tile_move};

#[derive(Default)]
pub struct TranslationState {
    pub selected: Vec<usize>,
    pub evaluation: Option<Result<Evaluation, String>>,
    pub revision: u64,
    active_request: Option<u64>,
}

pub enum TranslationAction {
    Move {
        movement: TileMove,
        bank_size: usize,
    },
    Reset,
    Begin,
    Evaluated {
        request_id: u64,
        result: Result<Evaluation, String>,
    },
}

impl TranslationState {
    pub fn busy(&self) -> bool {
        self.active_request.is_some()
    }

    pub fn checked(&self) -> bool {
        self.evaluation.as_ref().is_some_and(Result::is_ok)
    }
}

impl Reducible for TranslationState {
    type Action = TranslationAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let selected = self.selected.clone();
        match action {
            TranslationAction::Reset => Rc::new(Self {
                revision: self.revision.wrapping_add(1),
                ..Self::default()
            }),
            TranslationAction::Begin if !self.busy() && !self.checked() => {
                let revision = self.revision.wrapping_add(1);
                Rc::new(Self {
                    selected,
                    evaluation: None,
                    revision,
                    active_request: Some(revision),
                })
            }
            TranslationAction::Evaluated { request_id, result }
                if self.active_request == Some(request_id) =>
            {
                Rc::new(Self {
                    selected,
                    evaluation: Some(result),
                    revision: self.revision,
                    active_request: None,
                })
            }
            TranslationAction::Move {
                movement,
                bank_size,
            } if !self.busy() && !self.checked() => {
                let next = apply_tile_move(&selected, bank_size, movement);
                if next == selected {
                    return self;
                }
                Rc::new(Self {
                    selected: next,
                    evaluation: None,
                    revision: self.revision,
                    active_request: None,
                })
            }
            _ => self,
        }
    }
}
