use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_exercises::typed_vocabulary::{AnswerAction, AnswerState as DomainState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AnswerState(DomainState);

impl Deref for AnswerState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for AnswerState {
    type Action = AnswerAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Some(next) => Rc::new(Self(next)),
            None => self,
        }
    }
}
