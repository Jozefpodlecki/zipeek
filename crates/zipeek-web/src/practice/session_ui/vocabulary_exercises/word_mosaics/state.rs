use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_exercises::word_mosaics::{MosaicAction, MosaicState as DomainState};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MosaicState(DomainState);

impl Deref for MosaicState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for MosaicState {
    type Action = MosaicAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        Rc::new(Self(self.0.transition(action)))
    }
}
