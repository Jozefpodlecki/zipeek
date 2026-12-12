use std::{ops::Deref, rc::Rc};

use yew::Reducible;
use zipeek_exercises::character_hunt::{
    Candidate, Difficulty, HuntAction, HuntState as DomainState,
};

#[derive(Clone, PartialEq)]
pub struct HuntState(DomainState);

impl Deref for HuntState {
    type Target = DomainState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for HuntState {
    type Action = HuntAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match self.0.transition(action) {
            Some(next) => Rc::new(Self(next)),
            None => self,
        }
    }
}

impl HuntState {
    pub fn new(
        candidates: Vec<Candidate>,
        difficulty: Difficulty,
        rounds: Option<u16>,
        seed: u64,
    ) -> Self {
        Self(DomainState::new(candidates, difficulty, rounds, seed))
    }
}
