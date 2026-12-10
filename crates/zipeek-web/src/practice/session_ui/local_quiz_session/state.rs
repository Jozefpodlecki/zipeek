use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_exercises::local_quiz::{QuizInteraction, QuizInteractionAction};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct QuizInteractionState(QuizInteraction);

impl Deref for QuizInteractionState {
    type Target = QuizInteraction;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl Reducible for QuizInteractionState {
    type Action = QuizInteractionAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        Rc::new(Self(self.0.transition(action)))
    }
}
