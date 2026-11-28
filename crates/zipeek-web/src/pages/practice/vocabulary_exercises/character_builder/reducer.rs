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

#[cfg(test)]
mod tests {
    use super::*;

    fn submit(state: Rc<BuilderState>, automatic: bool) -> Rc<BuilderState> {
        state.reduce(BuilderAction::Submit {
            bank: vec!['你', '好'],
            expected: "你好".into(),
            retry: true,
            automatic,
        })
    }

    #[test]
    fn automatic_retry_blocks_edits_and_duplicate_submission_until_reset() {
        let state = Rc::new(BuilderState {
            selection: vec![1, 0],
            ..Default::default()
        });
        let state = submit(state, true);
        assert_eq!(state.phase, BuilderPhase::RetryDelay);
        assert_eq!(submit(state.clone(), true), state);
        assert_eq!(state.clone().reduce(BuilderAction::Remove(0)), state);
        let state = state.reduce(BuilderAction::Retry);
        assert!(state.selection.is_empty());
        assert!(state.editable());
        assert_eq!(state.mistakes, 1);
        assert_eq!(*state.reduce(BuilderAction::Reset), BuilderState::default());
    }

    #[test]
    fn review_freezes_selection_and_continue_is_idempotent() {
        let state = Rc::new(BuilderState {
            selection: vec![0, 1],
            ..Default::default()
        });
        let state = submit(state, false);
        assert_eq!(state.phase, BuilderPhase::Reviewed { correct: true });
        assert!(state.reviewed());
        assert_eq!(state.clone().reduce(BuilderAction::Remove(0)), state);
        let state = state.reduce(BuilderAction::Continue);
        assert_eq!(state.phase, BuilderPhase::Leaving { correct: true });
        assert_eq!(state.clone().reduce(BuilderAction::Continue), state);
    }

    #[test]
    fn incomplete_submission_and_duplicate_tiles_do_not_advance() {
        let state = Rc::new(BuilderState::default());
        assert_eq!(submit(state.clone(), false), state);
        let state = state.reduce(BuilderAction::Add {
            tile: 0,
            available: 2,
            capacity: 2,
        });
        let state = state.reduce(BuilderAction::Add {
            tile: 0,
            available: 2,
            capacity: 2,
        });
        assert_eq!(state.selection, vec![0]);
        assert_eq!(state.attempts, 0);
    }

    #[test]
    fn slot_moves_preserve_unique_tiles_and_manual_retry_clears_the_answer() {
        let state = Rc::new(BuilderState::default())
            .reduce(BuilderAction::Place {
                tile: 1,
                available: 2,
                capacity: 2,
                slot: 0,
            })
            .reduce(BuilderAction::Place {
                tile: 0,
                available: 2,
                capacity: 2,
                slot: 1,
            });
        assert_eq!(state.selection, vec![1, 0]);
        let state = submit(state, false);
        assert!(state.editable());
        assert!(state.selection.is_empty());
        assert!(state.retry_notice);
        assert_eq!((state.attempts, state.mistakes), (1, 1));
    }
}
