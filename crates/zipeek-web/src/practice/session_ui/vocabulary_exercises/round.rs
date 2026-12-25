use crate::practice::session_ui::preparation::PreparationError;
use std::collections::BTreeSet;
use zipeek_application::practice::session::PracticeSession;
use zipeek_core::WordId;
use zipeek_exercises::vocabulary_round::*;
use zipeek_pedagogy::learning::LearningItem;
use zipeek_pedagogy::learning::material_selection::{MaterialPriorities, MaterialSelectionPolicy};
use zipeek_services::learning::LearningHistoryRepository;
use zipeek_services::practice::{PracticeRepository, VocabularyCandidateRequest};

use zipeek_services::practice::VocabularySelection;

#[derive(Clone, PartialEq)]
pub struct VocabularyRequest {
    selection: VocabularySelection,
    options: VocabularyExerciseOptions,
    seed: u64,
    cache_key: String,
    sampling_seed: u64,
    priorities: MaterialPriorities,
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
            cache_key: format!(
                "{}:{}",
                saved.id,
                saved
                    .current_step()
                    .ok_or(PreparationError::Configuration)?
                    .configuration_id
            ),
            sampling_seed: saved.scheduling_seed,
            priorities: saved.material_priorities(options.capability()),
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
        history: &LearningHistoryRepository,
    ) -> Result<PreparedVocabulary, PreparationError> {
        let policy = MaterialSelectionPolicy::default();
        let mut priorities = self.priorities.clone();
        let ids = |items: BTreeSet<LearningItem>| {
            items
                .into_iter()
                .filter_map(|item| match item {
                    LearningItem::Vocabulary(id) => WordId::try_from(i64::from(id)).ok(),
                    _ => None,
                })
                .collect::<BTreeSet<_>>()
        };
        let assessed = ids(self.priorities.assessed());
        let mut words = repository
            .vocabulary_candidates(VocabularyCandidateRequest {
                key: &self.cache_key,
                source: &self.selection,
                options: self.options,
                seed: self.sampling_seed,
                assessed: &assessed,
                capacity: policy.cache_capacity,
                refill: policy.refill_size,
            })
            .await?;
        let existing = words.iter().map(|word| word.id).collect::<BTreeSet<_>>();
        words.extend(
            self.selection
                .load_targets(repository, &ids(self.priorities.pending()))
                .await?
                .into_iter()
                .filter(|word| !existing.contains(&word.id)),
        );
        let items = words
            .iter()
            .map(|word| LearningItem::Vocabulary(word.id.as_i32()))
            .collect::<Vec<_>>();
        for (event, evidence) in history
            .material_assessments(&items, self.options.capability())
            .await?
        {
            priorities.assess_recorded(&event, evidence, self.options.capability());
        }
        let words = prioritize_adaptive_vocabulary(
            words,
            self.options,
            self.seed,
            &priorities,
            MaterialSelectionPolicy::default().cache_capacity,
        );
        PreparedVocabulary::new_ranked(words, self.options, self.seed).map_err(|error| {
            PreparationError::InsufficientVocabulary {
                found: error.found,
                needed: error.needed,
            }
        })
    }
}
