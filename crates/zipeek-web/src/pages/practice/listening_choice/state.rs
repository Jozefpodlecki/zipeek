use std::rc::Rc;

use yew::Reducible;
use zipeek_core::Word;
use zipeek_exercises::listening_choice::ListeningQuestion;

#[derive(Clone, PartialEq)]
pub(super) enum VocabularyState {
    Loading,
    Ready(Vec<Word>),
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub(super) struct ListeningState {
    pub vocabulary: VocabularyState,
    pub question: Option<ListeningQuestion>,
    pub answer: Option<i32>,
    pub error: Option<String>,
}

impl Default for ListeningState {
    fn default() -> Self {
        Self {
            vocabulary: VocabularyState::Loading,
            question: None,
            answer: None,
            error: None,
        }
    }
}

pub(super) enum Action {
    LoadStarted,
    LoadFinished(Result<Vec<Word>, String>),
    SetQuestion(ListeningQuestion),
    Choose(i32),
    Fail(String),
    ClearError,
}

impl Reducible for ListeningState {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::LoadStarted => next = Self::default(),
            Action::LoadFinished(result) => {
                next.vocabulary = match result {
                    Ok(words) => VocabularyState::Ready(words),
                    Err(error) => VocabularyState::Failed(error),
                };
                next.question = None;
                next.answer = None;
                next.error = None;
            }
            Action::SetQuestion(question) => {
                next.question = Some(question);
                next.answer = None;
                next.error = None;
            }
            Action::Choose(id) => {
                if next.answer.is_none()
                    && next.question.as_ref().is_some_and(|question| {
                        question.choices.iter().any(|choice| choice.id == id)
                    })
                {
                    next.answer = Some(id);
                }
            }
            Action::Fail(error) => next.error = Some(error),
            Action::ClearError => next.error = None,
        }
        Rc::new(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_exercises::listening_choice::{ListeningQuestion, ListeningWord};

    #[test]
    fn answer_is_only_selected_once_and_reset_on_next_question() {
        let question = ListeningQuestion {
            spoken_hanzi: "你好".into(),
            correct_id: 1,
            choices: vec![ListeningWord { id: 1, hanzi: "你好".into() }],
        };
        let state = Rc::new(ListeningState::default()).reduce(Action::SetQuestion(question.clone()));
        let state = state.reduce(Action::Choose(1)).reduce(Action::Choose(2));
        assert_eq!(state.answer, Some(1));
        let state = state.reduce(Action::SetQuestion(question));
        assert_eq!(state.answer, None);
    }
}
