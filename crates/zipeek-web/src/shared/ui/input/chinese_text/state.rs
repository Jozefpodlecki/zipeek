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

