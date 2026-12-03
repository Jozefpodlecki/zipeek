use std::ops::Deref;
use std::rc::Rc;
pub use zipeek_exercises::grammar_learning::{
    LearningPhase, PracticeAction, can_advance, choice_indices, step_at, step_count,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PracticeState(pub zipeek_exercises::grammar_learning::PracticeState);

impl Deref for PracticeState {
    type Target = zipeek_exercises::grammar_learning::PracticeState;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl PracticeState {
    pub fn new(point_count: usize) -> Self {
        Self(zipeek_exercises::grammar_learning::PracticeState::new(
            point_count,
        ))
    }
}

impl yew::Reducible for PracticeState {
    type Action = PracticeAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        if next.0.apply(action) {
            Rc::new(next)
        } else {
            self
        }
    }
}

