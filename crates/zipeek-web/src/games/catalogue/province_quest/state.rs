use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_exercises::province_quest::{ProvinceQuestAction, ProvinceQuestState as DomainState};

#[derive(Clone, PartialEq, Default)]
pub struct ProvinceQuestState(DomainState);

impl Deref for ProvinceQuestState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for ProvinceQuestState {
    type Action = ProvinceQuestAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        Rc::new(Self(self.0.transition(action)))
    }
}
