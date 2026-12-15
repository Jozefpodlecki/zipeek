use std::{ops::Deref, rc::Rc};
use yew::Reducible;
use zipeek_browser::recognition_workspace::RecognitionInputKind;
pub use zipeek_application::dictionary::{InputKind, RecognitionAction, RecognitionEngine, RecognitionFailure};
use zipeek_application::dictionary::RecognitionWorkflow;

pub fn input_kind(value: RecognitionInputKind) -> InputKind {
    match value {
        RecognitionInputKind::Empty => InputKind::Empty,
        RecognitionInputKind::Drawing => InputKind::Drawing,
        RecognitionInputKind::Image => InputKind::Image,
        RecognitionInputKind::Mixed => InputKind::Mixed,
    }
}

#[derive(Clone, PartialEq, Default)]
pub struct RecognitionState(RecognitionWorkflow);

impl Deref for RecognitionState {
    type Target = RecognitionWorkflow;
    fn deref(&self) -> &Self::Target { &self.0 }
}

impl Reducible for RecognitionState {
    type Action = RecognitionAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        if next.0.apply(action) { Rc::new(next) } else { self }
    }
}
