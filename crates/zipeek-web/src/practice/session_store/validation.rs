use crate::practice::generated::GeneratedInstance;
use zipeek_exercises::practice_queue::requires_generation;

use zipeek_exercises::definition::{
    definition as exercise_definition, supports_resumable_session_host,
};

use std::collections::BTreeSet;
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
            || self.matching_mistake_tolerance > 2
            || !self.recognition_policy.valid()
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
                            ("test-exercise", ExerciseConfiguration::TestExercise(options)) => {
                                !(500..=60_000).contains(&options.duration_ms)
                            }
                            (
                                "image-vocabulary",
                                ExerciseConfiguration::ImageVocabulary(options),
                            ) => !options.valid(),
                            ("type", ExerciseConfiguration::TypeExercise(options)) => {
                                !options.valid()
                            }
                            ("listening-choice", ExerciseConfiguration::ListeningChoice(_))
                            | ("write-hanzi", ExerciseConfiguration::WriteHanzi(_))
                            | ("character-builder", ExerciseConfiguration::CharacterBuilder(_))
                            | ("sentence-builder", ExerciseConfiguration::SentenceBuilder(_)) => {
                                false
                            }
                            ("matching", ExerciseConfiguration::Matching(options)) => {
                                !(2..=7).contains(&options.pair_count)
                                    || options.formats.is_empty()
                                    || options.formats.iter().any(|format| {
                                        ExerciseVariant::from_seed_token(format)
                                            .is_none_or(|variant| variant.is_mcq())
                                    })
                            }
                            ("multiple-choice", ExerciseConfiguration::MultipleChoice(options)) => {
                                options.formats.is_empty()
                                    || options.formats.iter().any(|format| {
                                        ExerciseVariant::from_seed_token(format)
                                            .is_none_or(|variant| !variant.is_mcq())
                                    })
                            }
                            ("story-builder", ExerciseConfiguration::StoryBuilder(options)) => {
                                options.0.validate().is_err() || !options.1.valid()
                            }
                            (
                                "reading-comprehension",
                                ExerciseConfiguration::ReadingComprehension(options),
                            ) => options.0.validate().is_err() || !options.1.valid(),
                            (
                                "dialogue-response",
                                ExerciseConfiguration::DialogueResponse(options),
                            ) => options.0.validate().is_err() || !options.1.valid(),
                            (
                                "conversation-practice",
                                ExerciseConfiguration::ConversationPractice(options),
                            ) => options.0.validate().is_err() || !options.1.valid(),
                            ("phrase-builder", ExerciseConfiguration::PhraseBuilder(options)) => {
                                !options.valid()
                            }
                            (
                                "sentence-translation",
                                ExerciseConfiguration::SentenceTranslation(options),
                            ) => !valid_translation_direction(&options.direction),
                            (
                                "sentence-transformation",
                                ExerciseConfiguration::SentenceTransformation(options),
                            ) => !options.valid(),
                            ("build-hanzi", ExerciseConfiguration::BuildHanzi(options)) => {
                                !options.valid()
                            }
                            ("word-mosaics", ExerciseConfiguration::WordMosaics(options)) => {
                                !options.0.valid()
                            }
                            ("speaking", ExerciseConfiguration::Speaking(options)) => {
                                !options.0.valid()
                            }
                            ("fill-blank", ExerciseConfiguration::FillBlank(options)) => {
                                !options.0.valid()
                            }
                            ("audio-dictation", ExerciseConfiguration::AudioDictation(options)) => {
                                !options.0.valid()
                            }
                            ("spot-mistake", ExerciseConfiguration::SpotMistake(options)) => {
                                !options.0.valid()
                            }
                            ("character-hunt", ExerciseConfiguration::CharacterHunt(_)) => false,
                            _ => true,
                        }
                })
            || self.vocabulary.len() > 2
            || self.sentences.as_ref().is_some_and(|snapshot| {
                snapshot.validate().is_err()
                    || !self.exercise_configurations.keys().any(|id| {
                        exercise_definition(id)
                            .is_some_and(|entry| entry.material.accepts_saved_sentences())
                    })
            })
            || (if self.vocabulary.is_empty() {
                self.sentences.is_none()
                    || self.exercise_configurations.keys().any(|id| {
                        !exercise_definition(id)
                            .is_some_and(|entry| entry.material.accepts_saved_sentences())
                    })
            } else {
                self.vocabulary.contains_key("source") == self.vocabulary.contains_key("set_ids")
            })
            || !self
                .vocabulary
                .iter()
                .all(|(key, value)| match key.as_str() {
                    "source" | "set_ids" => !value.is_empty() && value.len() <= 16_384,
                    "difficulty" => {
                        Difficulty::parse(value).is_some()
                            && self.exercise_configurations.contains_key("character-hunt")
                    }
                    _ => false,
                })
        {
            return Err(PracticeSessionError::InvalidStoredSession);
        }
        for (index, step) in self.steps.iter().enumerate() {
            let needs_generation = requires_generation(&step.exercise_id);
            if step.id != format!("{}:{index}", self.id)
                || step.configuration_id != step.exercise_id
                || !self
                    .exercise_configurations
                    .contains_key(&step.configuration_id)
                || exercise_definition(&step.exercise_id).is_none()
                || step.learning_time.as_ref().is_some_and(|time| {
                    !self.submits_incrementally()
                        || time.validate().is_err()
                        || step
                            .finished_at
                            .is_none_or(|at| at.timestamp_millis() != time.utc_ms)
                        || index >= self.current
                })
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
                    match GeneratedInstance::decode(instance, &step.exercise_id) {
                        Err(_) => true,
                        Ok(GeneratedInstance::PhraseBuilder { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|config| match config {
                                ExerciseConfiguration::PhraseBuilder(options) => {
                                    *options != content.options
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::SentenceTranslation { sentence }) => {
                            self.sentences.as_ref().is_some_and(|snapshot| {
                                !snapshot.records().iter().any(|record| {
                                    record.hanzi == sentence.chinese
                                        && record.pinyin == sentence.pinyin
                                        && record.analysis.translation == sentence.english
                                })
                            })
                        }
                        Ok(GeneratedInstance::SentenceTransformation { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|config| match config {
                                ExerciseConfiguration::SentenceTransformation(options) => {
                                    options
                                        .patterns
                                        .pick(step.instance_seed)
                                        .ok_or_else(|| "Invalid grammar selection".to_owned())
                                        .and_then(|entry| content.validate_target(entry.label))
                                        .is_err()
                                        || self.sentences.as_ref().is_some_and(|snapshot| {
                                            !snapshot.records().iter().any(|record| {
                                                record.hanzi == content.original
                                                    && record.pinyin == content.original_pinyin
                                            })
                                        })
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::StoryBuilder { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::StoryBuilder(options) => {
                                    content.validate_settings(options.0).is_err()
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::ReadingComprehension { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::ReadingComprehension(options) => {
                                    content.validate(options.0.passage_sentences).is_err()
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::DialogueResponse { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::DialogueResponse(options) => {
                                    content.validate(options.0.chat_choices).is_err()
                                }
                                _ => true,
                            }),
                        Ok(GeneratedInstance::ConversationPractice { content }) => self
                            .exercise_configurations
                            .get(&step.configuration_id)
                            .is_none_or(|configuration| match configuration {
                                ExerciseConfiguration::ConversationPractice(options) => {
                                    content.validate(options.0.dialogue_turns).is_err()
                                }
                                _ => true,
                            }),
                        Ok(_) => false,
                    }
                })
                || (step.generated_instance.is_some() && step.generation_attempt == 0)
                || (matches!(
                    &step.readiness,
                    ExerciseReadiness::Generating | ExerciseReadiness::Failed(_)
                ) && step.generation_attempt == 0)
                || (matches!(
                    &step.readiness,
                    ExerciseReadiness::Queued | ExerciseReadiness::NeedsGeneration
                ) && step.generated_instance.is_some())
                || (matches!(&step.readiness, ExerciseReadiness::Failed(reason) if !reason.valid()))
                || (!needs_generation && step.generation_attempt != 0)
                || (step.generated_instance.is_some()
                    && !matches!(&step.readiness, ExerciseReadiness::Ready))
                || (!needs_generation
                    && !supports_resumable_session_host(&step.exercise_id)
                    && (!matches!(&step.readiness, ExerciseReadiness::Unavailable(_))
                        || step.generated_instance.is_some()))
                || (needs_generation
                    && matches!(&step.readiness, ExerciseReadiness::Ready)
                    && step.generated_instance.is_none())
                || (!needs_generation
                    && supports_resumable_session_host(&step.exercise_id)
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
