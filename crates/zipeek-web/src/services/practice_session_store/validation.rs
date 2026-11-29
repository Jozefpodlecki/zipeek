use zipeek_exercises::definition::definition as exercise_definition;

use std::collections::BTreeSet;
use zipeek_exercises::definition::supports_resumable_session_host;
use zipeek_exercises::character_hunt::Difficulty;

use super::{
    ExerciseConfiguration, ExerciseOutcome, ExerciseReadiness, PracticeSession,
    PracticeSessionError, resumable_scores_supported, valid_session_id,
    valid_translation_direction,
};
use zipeek_core::practice::ExerciseVariant;

impl PracticeSession {
    pub fn validate(&self) -> Result<(), PracticeSessionError> {
        if !valid_session_id(&self.id)
            || self.revision == u64::MAX
            || self.steps.is_empty()
            || self.steps.len() > 1_000
            || self.current > self.steps.len()
            || (self.completed_at.is_some() && !self.is_completed())
            || self.created_at.timestamp() <= 0
            || self.started_at.is_some_and(|at| at < self.created_at)
            || self.completed_at.is_some_and(|at| at < self.created_at)
            || self
                .completed_at
                .is_some_and(|at| self.started_at.is_none_or(|start| at < start))
            || !valid_translation_direction(self.translation_direction())
            || (!self.session_mode.is_endless()
                && self.exercise_configurations.len()
                    != self
                        .steps
                        .iter()
                        .map(|step| step.exercise_id.as_str())
                        .collect::<BTreeSet<_>>()
                        .len())
            || self
                .exercise_configurations
                .iter()
                .any(|(id, configuration)| {
                    (!self.session_mode.is_endless()
                        && !self.steps.iter().any(|step| step.exercise_id == *id))
                        || match (id.as_str(), configuration) {
                            #[cfg(debug_assertions)]
                            (
                                "test-exercise",
                                ExerciseConfiguration::TestExercise { duration_ms },
                            ) => !(500..=60_000).contains(duration_ms),
                            (
                                "image-vocabulary",
                                ExerciseConfiguration::ImageVocabulary(options),
                            ) => !options.valid(),
                            ("listening-choice", ExerciseConfiguration::ListeningChoice(_))
                            | ("write-hanzi", ExerciseConfiguration::WriteHanzi(_))
                            | ("type-pinyin", ExerciseConfiguration::TypePinyin(_))
                            | ("character-builder", ExerciseConfiguration::CharacterBuilder(_))
                            | ("sentence-builder", ExerciseConfiguration::SentenceBuilder(_)) => {
                                false
                            }
                            (
                                "matching",
                                ExerciseConfiguration::Quiz {
                                    formats,
                                    reverse_matching: _,
                                    pair_count,
                                    ai_generated: _,
                                    show_pinyin: _,
                                },
                            ) => {
                                !(2..=7).contains(pair_count)
                                    || formats.is_empty()
                                    || formats.iter().any(|format| {
                                        zipeek_core::practice::ExerciseVariant::from_seed_token(
                                            format,
                                        )
                                        .is_none_or(|variant| variant.is_mcq())
                                    })
                            }
                            (
                                "multiple-choice",
                                ExerciseConfiguration::Quiz {
                                    formats,
                                    reverse_matching,
                                    pair_count,
                                    ai_generated,
                                    show_pinyin: _,
                                },
                            ) => {
                                *reverse_matching
                                    || *ai_generated
                                    || *pair_count != 4
                                    || formats.is_empty()
                                    || formats.iter().any(|format| {
                                        zipeek_core::practice::ExerciseVariant::from_seed_token(
                                            format,
                                        )
                                        .is_none_or(|variant| !variant.is_mcq())
                                    })
                            }
                            (
                                "story-builder" | "reading-comprehension" | "conversation-practice",
                                ExerciseConfiguration::Narrative(options),
                            ) => options.validate().is_err(),
                            (
                                "sentence-translation",
                                ExerciseConfiguration::SentenceTranslation { direction },
                            ) => !valid_translation_direction(direction),
                            (
                                "sentence-transformation",
                                ExerciseConfiguration::SentenceTransformation(options),
                            ) => !options.valid(),
                            (_, ExerciseConfiguration::Standard) => matches!(
                                id.as_str(),
                                "matching"
                                    | "multiple-choice"
                                    | "write-hanzi"
                                    | "type-pinyin"
                                    | "character-builder"
                                    | "sentence-builder"
                                    | "sentence-translation"
                                    | "sentence-transformation"
                            ),
                            _ => true,
                        }
                })
            || (self.session_mode.is_endless() && self.is_completed())
            || self.vocabulary.len() > 2
            || (self.vocabulary.contains_key("source") == self.vocabulary.contains_key("set_ids"))
            || !self
                .vocabulary
                .iter()
                .all(|(key, value)| match key.as_str() {
                    "source" | "set_ids" => !value.is_empty() && value.len() <= 16_384,
                    "difficulty" => {
                        Difficulty::parse(value).is_some()
                            && self
                                .steps
                                .iter()
                                .any(|step| step.exercise_id == "character-hunt")
                    }
                    _ => false,
                })
        {
            return Err(PracticeSessionError::InvalidStoredSession);
        }
        for (index, step) in self.steps.iter().enumerate() {
            let needs_generation =
                zipeek_exercises::practice_queue::requires_generation(&step.exercise_id)
                    || (step.exercise_id == "matching"
                        && matches!(
                            self.exercise_configurations.get("matching"),
                            Some(ExerciseConfiguration::Quiz {
                                ai_generated: true,
                                ..
                            })
                        ));
            if step.id != format!("{}:{index}", self.id)
                || step.configuration_id != step.exercise_id
                || !self
                    .exercise_configurations
                    .contains_key(&step.configuration_id)
                || exercise_definition(&step.exercise_id).is_none()
                || (index < self.current && step.outcome.is_none())
                || (step.started_at.is_some() != step.finished_at.is_some()
                    && step.outcome.is_some())
                || (step.finished_at.is_some() && step.outcome.is_none())
                || step.started_at.is_some_and(|at| at < self.created_at)
                || step.finished_at.is_some_and(|at| at < self.created_at)
                || step
                    .finished_at
                    .is_some_and(|at| step.started_at.is_none_or(|start| at < start))
                || (index >= self.current && step.outcome.is_some())
                || (match step.exercise_id.as_str() {
                    "matching" | "multiple-choice" => {
                        step.quiz_format
                            .as_deref()
                            .and_then(ExerciseVariant::from_seed_token)
                            .is_none_or(|variant| {
                                variant.is_mcq() != (step.exercise_id == "multiple-choice")
                            })
                            || (step.exercise_id == "multiple-choice" && step.reverse_matching)
                    }
                    _ => step.quiz_format.is_some() || step.reverse_matching,
                })
                || step.generated_instance.as_ref().is_some_and(|instance| {
                    use crate::services::practice_generated::GeneratedInstance;
                    match GeneratedInstance::decode(instance, &step.exercise_id) {
                        Err(_) => true,
                        Ok(GeneratedInstance::StoryBuilder { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::Narrative(options) => {
                                    content.validate(options.passage_sentences).is_err()
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::ReadingComprehension { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::Narrative(options) => {
                                    content.validate(options.passage_sentences).is_err()
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::ConversationPractice { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::Narrative(options) => {
                                    content.validate(options.dialogue_turns).is_err()
                                }
                                _ => true,
                            }),
                        Ok(_) => false,
                    }
                })
                || (step.generated_instance.is_some() && step.generation_attempt == 0)
                || (step.generation_attempt > 3)
                || (matches!(
                    &step.readiness,
                    ExerciseReadiness::Generating | ExerciseReadiness::Failed(_)
                ) && step.generation_attempt == 0)
                || (matches!(
                    &step.readiness,
                    ExerciseReadiness::Queued | ExerciseReadiness::NeedsGeneration
                ) && step.generated_instance.is_some())
                || (matches!(&step.readiness, ExerciseReadiness::Failed(reason) if reason.trim().is_empty() || reason.len() > 512))
                || (!needs_generation && step.generation_attempt != 0)
                || (step.generated_instance.is_some()
                    && !matches!(&step.readiness, ExerciseReadiness::Ready))
                || (!needs_generation
                    && !supports_resumable_session_host(
                        &step.exercise_id,
                    )
                    && (!matches!(&step.readiness, ExerciseReadiness::Unavailable(_))
                        || step.generated_instance.is_some()))
                || (needs_generation
                    && matches!(&step.readiness, ExerciseReadiness::Ready)
                    && step.generated_instance.is_none())
                || (!needs_generation
                    && supports_resumable_session_host(
                        &step.exercise_id,
                    )
                    && (!matches!(&step.readiness, ExerciseReadiness::Ready)
                        || step.generated_instance.is_some()))
            {
                return Err(PracticeSessionError::InvalidStoredSession);
            }
            if let ExerciseReadiness::Unavailable(reason) = &step.readiness {
                if reason.trim().is_empty() || reason.len() > 512 {
                    return Err(PracticeSessionError::InvalidStoredSession);
                }
            }
            if let Some(outcome) = &step.outcome {
                match outcome {
                    ExerciseOutcome::Scored { earned, possible }
                        if *possible != 1
                            || *earned > 1
                            || !resumable_scores_supported(&step.exercise_id) =>
                    {
                        return Err(PracticeSessionError::InvalidStoredSession);
                    }
                    ExerciseOutcome::Assessed(assessment)
                        if !assessment.valid()
                            || !resumable_scores_supported(&step.exercise_id) =>
                    {
                        return Err(PracticeSessionError::InvalidStoredSession);
                    }
                    _ => {}
                }
            }
        }
        Ok(())
    }
}
