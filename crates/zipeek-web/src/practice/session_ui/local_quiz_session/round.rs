use std::collections::BTreeSet;
use zipeek_core::WordId;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::*;
use zipeek_pedagogy::learning::{LearningItem, material_selection::MaterialPriorities};
use zipeek_services::learning::LearningHistoryRepository;

use crate::practice::session_ui::preparation::PreparationError;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_application::practice::session::PracticeSession;
use zipeek_application::practice::session::PracticeStep;
use zipeek_services::practice::PracticeRepository;
use zipeek_services::practice::VocabularySelection;

#[derive(Clone, PartialEq)]
pub struct QuizRequest {
    source: VocabularySelection,
    seed: u64,
    format: ExerciseVariant,
    pair_count: usize,
    priorities: Option<MaterialPriorities>,
}

impl QuizRequest {
    pub fn from_session(
        saved: &PracticeSession,
        step: &PracticeStep,
        configuration: &ExerciseConfiguration,
    ) -> Result<Self, PreparationError> {
        let format = step
            .quiz_format
            .as_deref()
            .and_then(ExerciseVariant::from_seed_token)
            .ok_or(PreparationError::QuizFormat)?;
        let pair_count = match configuration {
            ExerciseConfiguration::Matching(options) if !format.is_mcq() => {
                usize::from(options.pair_count)
            }
            ExerciseConfiguration::MultipleChoice(options) if format.is_mcq() => options
                .counts
                .for_answer(format.modalities().1)
                .choose(step.instance_seed)
                .ok_or(PreparationError::Configuration)?,
            _ => return Err(PreparationError::Configuration),
        };
        if step.generated_instance.is_some() {
            return Err(PreparationError::Configuration);
        }
        let source = VocabularySelection::from_session(saved)?;
        Ok(Self {
            source,
            seed: step.instance_seed,
            format,
            pair_count,
            priorities: assessment_capability(format)
                .map(|capability| saved.material_priorities(capability)),
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
        history: &LearningHistoryRepository,
    ) -> Result<QuizRound, PreparationError> {
        let mut candidates = self
            .source
            .quiz_candidates(repository, self.seed, self.format.needs_image())
            .await?;
        if let Some(mut priorities) = self.priorities.clone() {
            if !self.format.needs_image() {
                let targets = priorities
                    .pending()
                    .iter()
                    .filter_map(|item| match item {
                        LearningItem::Vocabulary(id) => WordId::try_from(i64::from(*id)).ok(),
                        _ => None,
                    })
                    .collect::<BTreeSet<_>>();
                let existing = candidates
                    .iter()
                    .map(|word| word.id)
                    .collect::<BTreeSet<_>>();
                candidates.extend(
                    self.source
                        .quiz_targets(repository, &targets, self.seed)
                        .await?
                        .into_iter()
                        .filter(|word| !existing.contains(&word.id)),
                );
                if let Some(capability) = assessment_capability(self.format) {
                    let items = candidates
                        .iter()
                        .map(|word| LearningItem::Vocabulary(word.id))
                        .collect::<Vec<_>>();
                    for (event, evidence) in
                        history.material_assessments(&items, capability).await?
                    {
                        priorities.assess_recorded(&event, evidence, capability);
                    }
                }
                return prepare_adaptive_for_format(
                    &candidates,
                    self.seed,
                    self.format,
                    self.pair_count,
                    &priorities,
                )
                .map_err(PreparationError::Quiz);
            }
        }
        prepare_for_format_with_count(&candidates, self.seed, self.format, self.pair_count)
            .map_err(PreparationError::Quiz)
    }
}
