use super::super::character::{add_tile, place_tile, remove_tile};
use super::{
    state::{BuilderPhase, BuilderState},
    validation::selection_is_correct,
};
use std::rc::Rc;
use yew::Reducible;

pub(super) enum BuilderAction {
    Reset,
    Add {
        tile: usize,
        available: usize,
        capacity: usize,
    },
    Place {
        tile: usize,
        available: usize,
        capacity: usize,
        slot: usize,
    },
    Remove(usize),
    Submit {
        bank: Vec<char>,
        expected: String,
        retry: bool,
        automatic: bool,
    },
    Retry,
    Continue,
}

impl Reducible for BuilderState {
    type Action = BuilderAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            BuilderAction::Reset => return Rc::new(Self::default()),
            BuilderAction::Add {
                tile,
                available,
                capacity,
            } if self.editable() => {
                next.selection = add_tile(&self.selection, tile, available, capacity);
                next.retry_notice = false;
            }
            BuilderAction::Place {
                tile,
                available,
                capacity,
                slot,
            } if self.editable() => {
                next.selection = place_tile(&self.selection, tile, available, capacity, slot);
                next.retry_notice = false;
            }
            BuilderAction::Remove(slot) if self.editable() => {
                next.selection = remove_tile(&self.selection, slot);
                next.retry_notice = false;
            }
            BuilderAction::Submit {
                bank,
                expected,
                retry,
                automatic,
            } if self.editable() => {
                if self.selection.len() != expected.chars().count() {
                    return self;
                }
                let correct = selection_is_correct(&bank, &self.selection, &expected);
                next.attempts = self.attempts.saturating_add(1);
                next.mistakes = self.mistakes.saturating_add(u32::from(!correct));
                next.retry_notice = !correct && retry;
                next.phase = if !correct && retry {
                    if automatic {
                        BuilderPhase::RetryDelay
                    } else {
                        next.selection.clear();
                        BuilderPhase::Editing
                    }
                } else {
                    BuilderPhase::Reviewed { correct }
                };
            }
            BuilderAction::Retry if self.phase == BuilderPhase::RetryDelay => {
                next.selection.clear();
                next.phase = BuilderPhase::Editing;
            }
            BuilderAction::Continue => {
                if let BuilderPhase::Reviewed { correct } = self.phase {
                    next.phase = BuilderPhase::Leaving { correct };
                }
            }
            _ => return self,
        }
        Rc::new(next)
    }
}

