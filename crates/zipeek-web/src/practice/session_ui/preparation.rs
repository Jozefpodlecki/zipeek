use std::rc::Rc;
use zipeek_exercises::vocabulary_round::PreparedVocabulary;
use zipeek_services::learning::{LearningHistoryError, LearningHistoryRepository};

use super::listening_session::*;
use super::speaking_session::{PreparedSpeaking, SpeakingRequest};
use thiserror::Error;
use zipeek_exercises::listening_choice::ListeningError;
use zipeek_exercises::local_quiz::*;
use zipeek_services::speech::*;

use crate::app::*;
use crate::practice::generated::GeneratedInstanceError;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_application::practice::session::ExerciseReadiness;
use zipeek_application::practice::session::PracticeSession;
use zipeek_exercises::vocabulary_round::VocabularyExerciseOptions;
use zipeek_services::dictionary::*;
use zipeek_services::practice::PracticeRepository;

use super::local_quiz_session::QuizRequest;
use super::vocabulary_exercises::VocabularyRequest;
use zipeek_services::practice::VocabularySelectionError;

#[derive(Clone, PartialEq)]
pub enum PreparedExercise {
    Quiz(Rc<QuizRound>),
    Vocabulary(Rc<PreparedVocabulary>),
    Listening(Rc<PreparedListening>),
    Speaking(Rc<PreparedSpeaking>),
    Direct(DirectExercise),
    Inactive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectExercise {
    Authored,
    CharacterHunt,
    Generated,
    Plugin,
    SentenceBuilder,
    SentenceTransformation,
    SpotMistake,
    #[cfg(debug_assertions)]
    Test,
}

#[derive(Clone, PartialEq)]
pub enum PreparationRequest {
    Quiz(QuizRequest),
    Vocabulary(VocabularyRequest),
    Listening(ListeningRequest),
    Speaking(SpeakingRequest),
    Direct(DirectExercise),
    Inactive,
}

#[derive(Debug, Error)]
pub enum PreparationError {
    #[error(transparent)]
    History(#[from] LearningHistoryError),
    #[error(transparent)]
    Selection(#[from] VocabularySelectionError),
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error(transparent)]
    Generated(#[from] GeneratedInstanceError),
    #[error("Exercise configuration is missing or invalid")]
    Configuration,
    #[error(transparent)]
    CatalogueConfiguration(#[from] zipeek_application::practice::CatalogueConfigurationError),
    #[error("Exercise implementation is not registered in this product: {0}")]
    UnregisteredExercise(String),
    #[error("Quiz format is invalid for this exercise")]
    QuizFormat,
    #[error("Cannot construct a playable quiz: {0:?}")]
    Quiz(QuizError),
    #[error("Cannot construct listening choices: {0:?}")]
    Listening(ListeningError),
    #[error(transparent)]
    Speech(#[from] SpeechError),
    #[error("Not enough eligible words: found {found}, need {needed}")]
    InsufficientVocabulary { found: usize, needed: usize },
}

impl PreparationError {
    pub fn can_retry(&self) -> bool {
        matches!(
            self,
            Self::Dictionary(_) | Self::Speech(_) | Self::History(_)
        )
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::Dictionary(_) | Self::History(_) => "Could not prepare vocabulary. Try again.",
            Self::Speech(_) => {
                "Could not prepare pronunciation audio. Check speech availability and try again."
            }
            Self::Selection(_)
            | Self::InsufficientVocabulary { .. }
            | Self::Quiz(_)
            | Self::Listening(_) => {
                "The selected vocabulary cannot supply this exercise. Return to Practice to choose another selection."
            }
            Self::Generated(_) => {
                "The saved generated exercise could not be read. Return to Practice to restart the session."
            }
            Self::UnregisteredExercise(_) => {
                "This exercise is unavailable in this product. Return to Practice to choose another exercise."
            }
            Self::Configuration | Self::CatalogueConfiguration(_) | Self::QuizFormat => {
                "The saved exercise configuration is invalid. Return to Practice to restart the session."
            }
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
    pub fn from_session(
        saved: &PracticeSession,
        database: &Database,
    ) -> Result<Self, PreparationError> {
        let Some(step) = saved.current_step().filter(|_| !saved.is_completed()) else {
            return Ok(Self::Inactive);
        };
        if step.readiness != ExerciseReadiness::Ready {
            return Ok(Self::Inactive);
        }
        if !exercise_is_registered(database, &step.exercise_id) {
            return Err(PreparationError::UnregisteredExercise(
                step.exercise_id.clone(),
            ));
        }
        let configuration = saved
            .exercise_configurations
            .get(&step.configuration_id)
            .ok_or(PreparationError::Configuration)?;
        if !configuration.valid_for_exercise(&step.exercise_id) {
            return Err(PreparationError::Configuration);
        }
        if let Some(definition) = database.exercise_catalogue().find(&step.exercise_id) {
            configuration.validate_catalogue(definition)?;
        }
        if plugin_exercise_renderer(database, &step.exercise_id).is_some() {
            return Ok(Self::Direct(DirectExercise::Plugin));
        }
        let request = match configuration {
            ExerciseConfiguration::Matching(_) | ExerciseConfiguration::MultipleChoice(_) => {
                Self::Quiz(QuizRequest::from_session(saved, step, configuration)?)
            }
            ExerciseConfiguration::TypeExercise(options) => {
                Self::Vocabulary(VocabularyRequest::from_session(
                    saved,
                    VocabularyExerciseOptions::TypeExercise(*options),
                )?)
            }
            ExerciseConfiguration::CharacterBuilder(options) => {
                Self::Vocabulary(VocabularyRequest::from_session(
                    saved,
                    VocabularyExerciseOptions::CharacterBuilder(*options),
                )?)
            }
            ExerciseConfiguration::WordMosaics(options) => {
                Self::Vocabulary(VocabularyRequest::from_session(
                    saved,
                    VocabularyExerciseOptions::WordMosaics(options.0),
                )?)
            }
            ExerciseConfiguration::SentenceBuilder(_) => {
                Self::Direct(DirectExercise::SentenceBuilder)
            }
            ExerciseConfiguration::ImageVocabulary(_)
            | ExerciseConfiguration::PhraseBuilder(_)
            | ExerciseConfiguration::SentenceTranslation(_)
            | ExerciseConfiguration::StoryBuilder(_)
            | ExerciseConfiguration::ReadingComprehension(_)
            | ExerciseConfiguration::ConversationPractice(_)
            | ExerciseConfiguration::DialogueResponse(_) => Self::Direct(DirectExercise::Generated),
            ExerciseConfiguration::WriteHanzi(_) | ExerciseConfiguration::BuildHanzi(_) => {
                return Err(PreparationError::UnregisteredExercise(
                    step.exercise_id.clone(),
                ));
            }
            ExerciseConfiguration::ListeningChoice(options) => {
                Self::Listening(ListeningRequest::from_session(saved, *options)?)
            }
            ExerciseConfiguration::SentenceTransformation(_) => {
                Self::Direct(DirectExercise::SentenceTransformation)
            }
            ExerciseConfiguration::Speaking(options) => {
                Self::Speaking(SpeakingRequest::from_session(saved, options.0)?)
            }
            ExerciseConfiguration::CharacterHunt(_) => Self::Direct(DirectExercise::CharacterHunt),
            ExerciseConfiguration::FillBlank(_) | ExerciseConfiguration::AudioDictation(_) => {
                Self::Direct(DirectExercise::Authored)
            }
            ExerciseConfiguration::SpotMistake(_) => Self::Direct(DirectExercise::SpotMistake),
            #[cfg(debug_assertions)]
            ExerciseConfiguration::TestExercise(_) => Self::Direct(DirectExercise::Test),
        };
        Ok(request)
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
        speech: &SpeechService,
        history: &LearningHistoryRepository,
    ) -> Result<PreparedExercise, PreparationError> {
        match self {
            Self::Quiz(request) => request
                .prepare(repository, history)
                .await
                .map(Rc::new)
                .map(PreparedExercise::Quiz),
            Self::Vocabulary(request) => request
                .prepare(repository, history)
                .await
                .map(Rc::new)
                .map(PreparedExercise::Vocabulary),
            Self::Listening(request) => request
                .prepare(repository, speech)
                .await
                .map(Rc::new)
                .map(PreparedExercise::Listening),
            Self::Speaking(request) => request
                .prepare(repository, speech)
                .await
                .map(Rc::new)
                .map(PreparedExercise::Speaking),
            Self::Direct(exercise) => Ok(PreparedExercise::Direct(*exercise)),
            Self::Inactive => Ok(PreparedExercise::Inactive),
        }
    }
}
