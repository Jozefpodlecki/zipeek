use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct ChineseInputState {
    pub draft: String,
    pub composing: bool,
}

impl ChineseInputState {
    pub fn new(value: String) -> Self {
        Self {
            draft: value,
            composing: false,
        }
    }
}

pub(super) enum ChineseInputAction {
    External(String),
    Input(String),
    StartComposition,
    EndComposition(String),
    CancelComposition,
}

impl Reducible for ChineseInputState {
    type Action = ChineseInputAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            ChineseInputAction::External(value) if !next.composing => next.draft = value,
            ChineseInputAction::Input(value) if !next.composing => next.draft = value,
            ChineseInputAction::StartComposition => next.composing = true,
            ChineseInputAction::EndComposition(value) => {
                next.draft = value;
                next.composing = false;
            }
            ChineseInputAction::CancelComposition => next.composing = false,
            _ => {}
        }
        if *self == next {
            self
        } else {
            Rc::new(next)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_updates_do_not_erase_active_ime_composition() {
        let state = Rc::new(ChineseInputState::new(String::new()))
            .reduce(ChineseInputAction::StartComposition)
            .reduce(ChineseInputAction::Input("ni".into()))
            .reduce(ChineseInputAction::External("old".into()));
        assert_eq!(state.draft, "");
        assert!(state.composing);
        let state = state.reduce(ChineseInputAction::EndComposition("你".into()));
        assert_eq!(state.draft, "你");
        assert!(!state.composing);
    }

    #[test]
    fn authoritative_value_resets_after_composition() {
        let state = Rc::new(ChineseInputState::new("你".into()))
            .reduce(ChineseInputAction::External(String::new()));
        assert_eq!(state.draft, "");
    }

    #[test]
    fn cancellation_allows_external_changes() {
        let state = Rc::new(ChineseInputState::new(String::new()))
            .reduce(ChineseInputAction::StartComposition)
            .reduce(ChineseInputAction::CancelComposition)
            .reduce(ChineseInputAction::External("你好".into()));
        assert_eq!(state.draft, "你好");
        assert!(!state.composing);
    }
}
