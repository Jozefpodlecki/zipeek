use zipeek_core::Word;
use super::ListeningQuestion;

#[derive(Clone, PartialEq)]
pub enum VocabularyState {
    Loading,
    Ready(Vec<Word>),
    Failed(String),
}

#[derive(Clone, PartialEq)]
pub struct ListeningState {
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

pub enum ListeningAction {
    LoadStarted,
    LoadFinished(Result<Vec<Word>, String>),
    SetQuestion(ListeningQuestion),
    Choose(i32),
    Fail(String),
    ClearError,
}

impl ListeningState {
    pub fn transition(&self, action: ListeningAction) -> Self {
        let mut next = self.clone();
        match action {
            ListeningAction::LoadStarted => next = Self::default(),
            ListeningAction::LoadFinished(result) => {
                next.vocabulary = match result {
                    Ok(words) => VocabularyState::Ready(words),
                    Err(error) => VocabularyState::Failed(error),
                };
                next.question = None;
                next.answer = None;
                next.error = None;
            }
            ListeningAction::SetQuestion(question) => {
                next.question = Some(question);
                next.answer = None;
                next.error = None;
            }
            ListeningAction::Choose(id) => {
                if next.answer.is_none()
                    && next.question.as_ref().is_some_and(|question| {
                        question.choices.iter().any(|choice| choice.id == id)
                    })
                {
                    next.answer = Some(id);
                }
            }
            ListeningAction::Fail(error) => next.error = Some(error),
            ListeningAction::ClearError => next.error = None,
        }
        next
    }
}
