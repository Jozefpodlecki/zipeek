use zipeek_services::practice::PracticeRepository;
use crate::practice::session_ui::preparation::PreparationError;
use zipeek_application::practice::session::PracticeSession;
use zipeek_exercises::vocabulary_round::{PreparedVocabulary, VocabularyExerciseOptions};

use zipeek_services::practice::VocabularySelection;

#[derive(Clone, PartialEq)]
pub struct VocabularyRequest {
    selection: VocabularySelection,
    options: VocabularyExerciseOptions,
    seed: u64,
}

impl VocabularyRequest {
    pub fn from_session(
        saved: &PracticeSession,
        options: VocabularyExerciseOptions,
    ) -> Result<Self, PreparationError> {
        let seed = saved
            .current_step()
            .ok_or(PreparationError::Configuration)?
            .instance_seed;
        Ok(Self {
            selection: VocabularySelection::from_session(saved)?,
            options,
            seed,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
    ) -> Result<PreparedVocabulary, PreparationError> {
        let words = self
            .selection
            .load(
                repository,
                matches!(self.options, VocabularyExerciseOptions::WordMosaics(_)),
            )
            .await?;
        PreparedVocabulary::new(words, self.options, self.seed).map_err(|error| {
            PreparationError::InsufficientVocabulary {
                found: error.found,
                needed: error.needed,
            }
        })
    }
}
