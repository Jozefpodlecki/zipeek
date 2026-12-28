use std::rc::Rc;
use yew::Reducible;
use zipeek_core::{Hsk3Level, HskLevel};

#[derive(Clone, PartialEq)]
pub struct SetupState {
    pub level: HskLevel,
}

pub enum SetupAction {
    SelectHsk(HskLevel),
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            level: HskLevel::Hsk3(Hsk3Level::One),
        }
    }
}

impl Reducible for SetupState {
    type Action = SetupAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SetupAction::SelectHsk(level) => next.level = level,
        }
        next.into()
    }
}
