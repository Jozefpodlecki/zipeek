use std::rc::Rc;

use yew::Reducible;
use zipeek_ai_protocol::Evaluation;

#[derive(Default)]
pub(super) struct TranslationState {
    pub selected: Vec<usize>,
    pub evaluation: Option<Result<Evaluation, String>>,
    pub revision: u64,
    active_request: Option<u64>,
}

pub(super) enum TranslationAction {
    Select(usize),
    Remove(usize),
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
        let mut selected = self.selected.clone();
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
            TranslationAction::Select(index)
                if !self.busy() && !self.checked() && !selected.contains(&index) =>
            {
                selected.push(index);
                Rc::new(Self {
                    selected,
                    evaluation: None,
                    revision: self.revision,
                    active_request: None,
                })
            }
            TranslationAction::Remove(position)
                if !self.busy() && !self.checked() && position < selected.len() =>
            {
                selected.remove(position);
                Rc::new(Self {
                    selected,
                    evaluation: None,
                    revision: self.revision,
                    active_request: None,
                })
            }
            _ => self,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{TranslationAction, TranslationState};
    use std::rc::Rc;
    use yew::Reducible;

    #[test]
    fn reset_invalidates_pending_evaluation_and_retains_no_score() {
        let state = Rc::new(TranslationState::default()).reduce(TranslationAction::Select(0));
        let state = state.reduce(TranslationAction::Begin);
        let request_id = state.revision;
        assert!(state.busy());
        let state = state.reduce(TranslationAction::Select(1));
        assert_eq!(state.selected, vec![0]);
        let state = state.reduce(TranslationAction::Reset);
        let state = state.reduce(TranslationAction::Evaluated {
            request_id,
            result: Err("late result".into()),
        });
        assert!(state.selected.is_empty());
        assert!(state.evaluation.is_none());
        assert!(!state.busy());
    }

    #[test]
    fn failed_evaluation_can_retry_with_a_new_identifier() {
        let state = Rc::new(TranslationState::default()).reduce(TranslationAction::Begin);
        let first = state.revision;
        let state = state.reduce(TranslationAction::Evaluated {
            request_id: first,
            result: Err("disconnected".into()),
        });
        assert!(!state.busy());
        assert!(!state.checked());
        let state = state.reduce(TranslationAction::Begin);
        assert_ne!(state.revision, first);
        let state = state.reduce(TranslationAction::Evaluated {
            request_id: first,
            result: Err("stale".into()),
        });
        assert!(state.busy());
        assert!(state.evaluation.is_none());
    }

    #[test]
    fn selection_uses_distinct_occurrences_and_removes_by_position() {
        let state = Rc::new(TranslationState::default())
            .reduce(TranslationAction::Select(2))
            .reduce(TranslationAction::Select(4))
            .reduce(TranslationAction::Select(2));
        assert_eq!(state.selected, vec![2, 4]);
        let state = state.reduce(TranslationAction::Remove(0));
        assert_eq!(state.selected, vec![4]);
    }
}
