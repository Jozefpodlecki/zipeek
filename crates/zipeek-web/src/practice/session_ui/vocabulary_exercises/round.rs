use std::collections::{BTreeMap, BTreeSet};
use zipeek_core::WordId;
use zipeek_pedagogy::learning::{LearningItem, assessment::ExerciseOutcome};
use zipeek_services::practice::PracticeRepository;
use crate::practice::session_ui::preparation::PreparationError;
use zipeek_application::practice::session::PracticeSession;
use zipeek_exercises::vocabulary_round::*;

use zipeek_services::practice::VocabularySelection;

#[derive(Clone, PartialEq)]
pub struct VocabularyRequest {
    selection: VocabularySelection,
    options: VocabularyExerciseOptions,
    seed: u64,
    exposures: BTreeMap<WordId, usize>,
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
        let mut exposures = BTreeMap::new();
        for step in saved.steps.iter().take(saved.current) {
            if let Some(ExerciseOutcome::Assessed(assessment)) = &step.outcome {
                let ids = assessment.item_evidence.iter().filter_map(|evidence| {
                    match &evidence.item {
                        Some(LearningItem::Vocabulary(id)) => WordId::try_from(i64::from(*id)).ok(),
                        _ => None,
                    }
                }).collect::<BTreeSet<_>>();
                for id in ids {
                    *exposures.entry(id).or_insert(0) += 1;
                }
            }
        }
        Ok(Self {
            selection: VocabularySelection::from_session(saved)?,
            options,
            seed,
            exposures,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
    ) -> Result<PreparedVocabulary, PreparationError> {
        let words = self.selection.load_exact(repository).await?;
        let words = prioritize_vocabulary(words, self.options, self.seed, &self.exposures, 128);
        PreparedVocabulary::new_ranked(words, self.options, self.seed).map_err(|error| {
            PreparationError::InsufficientVocabulary {
                found: error.found,
                needed: error.needed,
            }
        })
    }
}
