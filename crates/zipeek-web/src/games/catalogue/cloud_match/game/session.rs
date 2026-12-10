use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_exercises::cloud_match::{CloudAction, CloudSession as DomainState};

#[derive(Clone, PartialEq, Default)]
pub struct CloudSession(DomainState);

impl Deref for CloudSession {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for CloudSession {
    type Action = CloudAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Some(next) => Rc::new(Self(next)),
            None => self,
        }
    }
}
