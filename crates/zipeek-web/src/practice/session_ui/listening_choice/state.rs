use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_exercises::listening_choice::ListeningState as DomainState;
pub use zipeek_exercises::listening_choice::{ListeningAction as Action, VocabularyState};

#[derive(Clone, Default, PartialEq)]
pub struct ListeningState(DomainState);

impl Deref for ListeningState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for ListeningState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        Rc::new(Self(self.0.transition(action)))
    }
}
