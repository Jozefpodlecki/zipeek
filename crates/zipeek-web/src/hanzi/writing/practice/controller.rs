use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_hanzi_writing::practice::{WritingAction, WritingState as DomainState};

use super::targets::TARGETS;

#[derive(Clone, PartialEq)]
pub struct WritingState(DomainState);

impl WritingState {
    pub fn hosted(lock_completed: bool) -> Self {
        Self(DomainState::new(lock_completed, TARGETS.len()))
    }
}

impl Deref for WritingState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for WritingState {
    type Action = WritingAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Some(next) => Rc::new(Self(next)),
            None => self,
        }
    }
}
