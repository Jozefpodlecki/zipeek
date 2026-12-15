use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_application::personal_data::{WordSetsAction, WordSetsState as CollectionState};
use zipeek_db::word_sets::WordSetId;

#[derive(Clone, PartialEq)]
pub struct WordSetsState(CollectionState);

impl WordSetsState {
    pub fn loading(target: Option<WordSetId>) -> Self {
        Self(CollectionState::loading(target))
    }
}

impl Deref for WordSetsState {
    type Target = CollectionState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for WordSetsState {
    type Action = WordSetsAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        next.0.apply(action);
        Rc::new(next)
    }
}
