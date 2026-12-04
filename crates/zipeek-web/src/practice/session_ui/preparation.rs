use std::rc::Rc;

use thiserror::Error;
use zipeek_exercises::local_quiz::{QuizError, QuizRound};

use crate::platform::database::queries::DbError;
use crate::practice::{PracticeRepository, PracticeSession};
use crate::practice::generated::GeneratedInstanceError;
use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::options::VocabularyExerciseOptions;

use super::local_quiz_session::QuizRequest;
use super::vocabulary_exercises::{PreparedVocabulary, VocabularyRequest, VocabularySelectionError};

#[derive(Clone, PartialEq)]
pub enum PreparedExercise {
    Quiz(Rc<QuizRound>),
    Vocabulary(Rc<PreparedVocabulary>),
    Registered,
}

#[derive(Clone, PartialEq)]
pub enum PreparationRequest {
    Quiz(QuizRequest),
    Vocabulary(VocabularyRequest),
}

#[derive(Debug, Error)]
pub enum PreparationError {
    #[error(transparent)]
    Selection(#[from] VocabularySelectionError),
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Generated(#[from] GeneratedInstanceError),
    #[error("Generated matching content is missing")]
    MissingGenerated,
    #[error("Exercise configuration is missing or invalid")]
    Configuration,
    #[error("Quiz format is invalid for this exercise")]
    QuizFormat,
    #[error("Cannot construct a playable quiz: {0:?}")]
    Quiz(QuizError),
    #[error("Not enough eligible words: found {found}, need {needed}")]
    InsufficientVocabulary { found: usize, needed: usize },
}

impl PreparationError {
    pub fn can_retry(&self) -> bool {
        matches!(self, Self::Dictionary(_))
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Dictionary(_) => "Could not prepare vocabulary. Try again.",
            Self::Selection(_) | Self::InsufficientVocabulary { .. } | Self::Quiz(_) =>
                "The selected vocabulary cannot supply this exercise. Return to Practice to choose another selection.",
            Self::Generated(_) | Self::MissingGenerated =>
                "The saved generated exercise could not be read. Return to Practice to restart the session.",
            Self::Configuration | Self::QuizFormat =>
                "The saved exercise configuration is invalid. Return to Practice to restart the session.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PreparationFailure(Rc<PreparationError>);

impl PartialEq for PreparationFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl From<PreparationError> for PreparationFailure {
    fn from(error: PreparationError) -> Self {
        Self(Rc::new(error))
    }
}

impl PreparationFailure {
    pub fn error(&self) -> &PreparationError {
        &self.0
    }
}

impl PreparationRequest {
    pub fn from_session(saved: &PracticeSession) -> Result<Option<Self>, PreparationError> {
        let Some(step) = saved.current_step().filter(|_| !saved.is_completed()) else {
            return Ok(None);
        };
        let configuration = saved.exercise_configurations.get(&step.configuration_id)
            .ok_or(PreparationError::Configuration)?;
        let request = match configuration {
            ExerciseConfiguration::Matching(_) | ExerciseConfiguration::MultipleChoice(_) =>
                Self::Quiz(QuizRequest::from_session(saved, step, configuration)?),
            ExerciseConfiguration::TypeExercise(options) =>
                Self::Vocabulary(VocabularyRequest::from_session(saved, VocabularyExerciseOptions::TypeExercise(*options))?),
            ExerciseConfiguration::CharacterBuilder(options) =>
                Self::Vocabulary(VocabularyRequest::from_session(saved, VocabularyExerciseOptions::CharacterBuilder(*options))?),
            ExerciseConfiguration::WordMosaics(options) =>
                Self::Vocabulary(VocabularyRequest::from_session(saved, VocabularyExerciseOptions::WordMosaics(options.0))?),
            ExerciseConfiguration::SentenceBuilder(_)
            | ExerciseConfiguration::ImageVocabulary(_)
            | ExerciseConfiguration::WriteHanzi(_)
            | ExerciseConfiguration::BuildHanzi(_)
            | ExerciseConfiguration::ListeningChoice(_)
            | ExerciseConfiguration::SentenceTranslation(_)
            | ExerciseConfiguration::StoryBuilder(_)
            | ExerciseConfiguration::ReadingComprehension(_)
            | ExerciseConfiguration::ConversationPractice(_)
            | ExerciseConfiguration::SentenceTransformation(_)
            | ExerciseConfiguration::Speaking(_)
            | ExerciseConfiguration::CharacterHunt(_)
            | ExerciseConfiguration::FillBlank(_)
            | ExerciseConfiguration::AudioDictation(_)
            | ExerciseConfiguration::SpotMistake(_) => return Ok(None),
            #[cfg(debug_assertions)]
            ExerciseConfiguration::TestExercise(_) => return Ok(None),
        };
        Ok(Some(request))
    }

    pub async fn prepare(&self, repository: &PracticeRepository) -> Result<PreparedExercise, PreparationError> {
        match self {
            Self::Quiz(request) => request.prepare(repository).await.map(Rc::new).map(PreparedExercise::Quiz),
            Self::Vocabulary(request) => request.prepare(repository).await.map(Rc::new).map(PreparedExercise::Vocabulary),
        }
    }
}
