use std::collections::BTreeSet;

use thiserror::Error;
use web_sys::Storage;
use yew::prelude::*;
use zipeek_core::WordId;
use zipeek_db::word_sets::{MAX_WORDS, MIN_PRACTICE_WORDS};

use crate::platform::{
    database::queries::DbError, service_hooks::use_database_service, storage::use_local_storage,
};
use crate::profile::read_saved_checked;
use crate::settings::{PreferencesService, use_preferences_service};
use crate::statistics::{AnalysisError, LearningHistoryRepository, current_analysis};

use super::repository::{PracticeRepository, use_practice_repository};

#[derive(Debug, Error)]
pub enum RecallReviewError {
    #[error("Enable learning recording to use Recall review")]
    Disabled,
    #[error("Learning preferences unavailable: {0}")]
    Preference(String),
    #[error("Saved exclusions unavailable: {0}")]
    Exclusions(String),
    #[error(transparent)]
    Analysis(#[from] AnalysisError),
    #[error(transparent)]
    Dictionary(#[from] DbError),
    #[error("Recall review requires at least {minimum} eligible words; {available} available")]
    InsufficientWords { minimum: usize, available: usize },
    #[error("Recall review supports Multiple Choice and dictionary-based Matching")]
    UnsupportedExercise,
    #[error("Current review vocabulary is unavailable")]
    Unavailable,
}

#[derive(Clone)]
pub struct RecallReviewSource {
    history: LearningHistoryRepository,
    vocabulary: PracticeRepository,
    preferences: PreferencesService,
    storage: Storage,
}

impl RecallReviewSource {
    fn require_consent(&self) -> Result<(), RecallReviewError> {
        match self.preferences.recording_enabled() {
            Ok(true) => Ok(()),
            Ok(false) => Err(RecallReviewError::Disabled),
            Err(error) => Err(RecallReviewError::Preference(error)),
        }
    }

    fn exclusions(&self) -> Result<BTreeSet<WordId>, RecallReviewError> {
        read_saved_checked(&self.storage).map_err(RecallReviewError::Exclusions)
    }

    pub async fn snapshot(&self) -> Result<Vec<i32>, RecallReviewError> {
        self.require_consent()?;
        let analysis = current_analysis(&self.history).await?;
        self.require_consent()?;
        let excluded = self.exclusions()?;
        let candidates: Vec<_> = analysis
            .review_word_ids()
            .filter(|id| !excluded.contains(id))
            .collect();
        let mut playable = Vec::new();
        for chunk in candidates.chunks(MAX_WORDS) {
            let ids = chunk.iter().copied().collect();
            playable.extend(
                self.vocabulary
                    .practice_eligible_words_by_ids(&ids)
                    .await?
                    .into_iter()
                    .map(|word| word.id),
            );
            self.require_consent()?;
            if playable.len() >= MAX_WORDS {
                break;
            }
        }
        let current = current_analysis(&self.history).await?;
        self.require_consent()?;
        let excluded = self.exclusions()?;
        let still_review: BTreeSet<_> = current.review_word_ids().collect();
        let ids: Vec<_> = playable
            .into_iter()
            .filter(|id| still_review.contains(id) && !excluded.contains(id))
            .take(MAX_WORDS)
            .map(WordId::as_i32)
            .collect();
        if ids.len() < MIN_PRACTICE_WORDS {
            return Err(RecallReviewError::InsufficientWords {
                minimum: MIN_PRACTICE_WORDS,
                available: ids.len(),
            });
        }
        Ok(ids)
    }
}

#[hook]
pub fn use_recall_review_source() -> RecallReviewSource {
    let history = LearningHistoryRepository::new(use_database_service());
    let vocabulary = use_practice_repository();
    let preferences = use_preferences_service();
    let storage = use_local_storage();
    RecallReviewSource {
        history,
        vocabulary,
        preferences,
        storage,
    }
}
