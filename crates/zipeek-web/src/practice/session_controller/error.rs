use crate::courses::MaterialAcquisitionError;
use crate::practice::recall_review::RecallReviewError;
use crate::practice::session_store::PracticeSessionError;
use zipeek_services::speech::SpeechError;
use thiserror::Error;
use zipeek_application::practice::session::{SessionPreparationError, SessionStateError};
use zipeek_application::practice::{MaterialValidationFailure, SessionVocabularyError};
use zipeek_core::WordIdError;
use zipeek_services::ServiceError;
use zipeek_services::dictionary::DbError;

#[derive(Debug, Error)]
pub enum SessionLaunchError {
    #[error(transparent)]
    MaterialValidation(#[from] MaterialValidationFailure),
    #[error("Recognition policy unavailable: {0}")]
    RecognitionPolicy(String),
    #[error("Acquired vocabulary unavailable: {0}")]
    AcquiredVocabulary(String),
    #[error("Acquired material unavailable: {0}")]
    Acquisition(#[from] MaterialAcquisitionError),
    #[error("Vocabulary unavailable: {0}")]
    Vocabulary(#[from] DbError),
    #[error("Invalid vocabulary identity: {0}")]
    WordIdentity(#[from] WordIdError),
    #[error("Sentence repository unavailable: {0}")]
    SentenceRepository(#[source] ServiceError),
    #[error(transparent)]
    VocabularySource(#[from] SessionVocabularyError),
    #[error("Exercise is unavailable in this product or dictionary: {0}")]
    UnregisteredExercise(String),
    #[error("Exercise configuration is not admitted by the dictionary: {0}")]
    CatalogueConfiguration(#[from] zipeek_application::practice::CatalogueConfigurationError),
    #[error(transparent)]
    CatalogueRequirements(#[from] zipeek_application::practice::session::CatalogueRequirementsError),
    #[error("Choose valid exercise settings")]
    InvalidExerciseSettings,
    #[error("Select supported exercises and a valid Practice session mode")]
    UnsupportedSession,
    #[error("Configure an AI model in Settings before starting generated exercises")]
    MissingAiModel,
    #[error("Local sessions require 1 to 20 exercises")]
    InvalidLength,
    #[error("Word Sets unavailable: {0}")]
    WordSetsUnavailable(String),
    #[error("{0}")]
    InvalidWordSet(String),
    #[error(transparent)]
    RecallReview(#[from] RecallReviewError),
    #[error("Sentence material unavailable: {0}")]
    SentenceMaterial(String),
    #[error(transparent)]
    VocabularySelection(#[from] zipeek_services::practice::VocabularySelectionError),
    #[error("Choose a saved Word Set")]
    MissingWordSet,
    #[error("Choose a valid Picture Vocabulary grid and answer count")]
    InvalidImageVocabulary,
    #[error("Select an available Sentence Transformation pattern")]
    InvalidTransformation,
    #[error("{0}")]
    InvalidNarrative(String),
    #[error("Image preflight failed: {0}")]
    ImagePreflight(String),
    #[error("Speech preflight failed: {0}")]
    SpeechPreflight(#[source] SpeechError),
    #[error("Cannot prepare local session: {0:?}")]
    Preparation(#[source] SessionStateError),
    #[error("Cannot prepare exercise formats: {0:?}")]
    QuizFormats(#[source] SessionStateError),
    #[error("{0}")]
    Randomness(String),
    #[error("Invalid prepared session: {0:?}")]
    InvalidSession(#[source] SessionStateError),
    #[error("Cannot save local session: {0:?}")]
    Persistence(#[source] PracticeSessionError),
}

impl From<SessionPreparationError> for SessionLaunchError {
    fn from(error: SessionPreparationError) -> Self {
        match error {
            SessionPreparationError::InvalidExerciseSettings => Self::InvalidExerciseSettings,
            SessionPreparationError::UnsupportedSession => Self::UnsupportedSession,
            SessionPreparationError::UnsupportedRecallReview => {
                Self::RecallReview(RecallReviewError::UnsupportedExercise)
            }
            SessionPreparationError::UnsupportedAcquiredVocabulary => Self::AcquiredVocabulary(
                "Choose local Matching or Multiple Choice for acquired vocabulary".into(),
            ),
            SessionPreparationError::SentenceMaterial(error) => Self::SentenceMaterial(error),
            SessionPreparationError::InvalidLength => Self::InvalidLength,
            SessionPreparationError::InvalidImageVocabulary => Self::InvalidImageVocabulary,
            SessionPreparationError::InvalidTransformation => Self::InvalidTransformation,
            SessionPreparationError::InvalidNarrative(error) => Self::InvalidNarrative(error),
            SessionPreparationError::VocabularySource(error) => Self::VocabularySource(error),
            SessionPreparationError::Preparation(error) => Self::Preparation(error),
            SessionPreparationError::QuizFormats(error) => Self::QuizFormats(error),
            SessionPreparationError::InvalidSession(error) => Self::InvalidSession(error),
        }
    }
}
