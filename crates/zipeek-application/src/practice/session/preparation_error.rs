use super::super::SessionVocabularyError;
use super::SessionStateError;

#[derive(Debug)]
pub enum SessionPreparationError {
    InvalidExerciseSettings,
    UnsupportedSession,
    UnsupportedRecallReview,
    UnsupportedAcquiredVocabulary,
    InvalidLength,
    SentenceMaterial(String),
    InsufficientAcquiredVocabulary,
    InvalidImageVocabulary,
    InvalidTransformation,
    InvalidNarrative(String),
    VocabularySource(SessionVocabularyError),
    Preparation(SessionStateError),
    QuizFormats(SessionStateError),
    InvalidSession(SessionStateError),
}

impl From<SessionVocabularyError> for SessionPreparationError {
    fn from(error: SessionVocabularyError) -> Self {
        Self::VocabularySource(error)
    }
}
