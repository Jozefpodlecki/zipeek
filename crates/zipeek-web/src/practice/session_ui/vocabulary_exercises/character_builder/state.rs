use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_exercises::character_builder::{BuilderAction, BuilderState as DomainState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuilderState(DomainState);

impl Deref for BuilderState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for BuilderState {
    type Action = BuilderAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Some(next) => Rc::new(Self(next)),
            None => self,
        }
    }
}
