use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_hanzi_writing::practice::{WritingAction, WritingState as DomainState};

#[derive(Clone, PartialEq)]
pub struct WritingState(DomainState);

impl WritingState {
    pub fn new(lock_completed: bool, target_count: usize) -> Self {
        Self(DomainState::new(lock_completed, target_count))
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
