use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::local_quiz::needs_waveform;
use zipeek_exercises::material::{ExerciseMaterialPlan, MaterialPlan};
use zipeek_exercises::practice_draft::PracticeDraft;

use super::super::ExerciseConfiguration;
use super::{PracticeSession, SessionPreparationError};

#[derive(Debug, Clone, Copy)]
pub struct SessionRequirements {
    pub text_ai: bool,
    pub waveform: bool,
    pub quiz_images: bool,
}

impl SessionRequirements {
    pub(super) fn for_launch(draft: &PracticeDraft, plan: &MaterialPlan) -> Self {
        Self {
            text_ai: plan.requires_text_ai(),
            waveform: needs_waveform(draft.active_formats()),
            quiz_images: draft
                .active_formats()
                .into_iter()
                .any(ExerciseVariant::needs_image),
        }
    }

    pub(super) fn for_replay(saved: &PracticeSession) -> Result<Self, SessionPreparationError> {
        let waveform =
            saved
                .exercise_configurations
                .values()
                .any(|configuration| match configuration {
                    ExerciseConfiguration::Matching(options) => needs_waveform(
                        options
                            .formats
                            .iter()
                            .filter_map(|format| ExerciseVariant::from_seed_token(format)),
                    ),
                    ExerciseConfiguration::MultipleChoice(options) => needs_waveform(
                        options
                            .formats
                            .iter()
                            .filter_map(|format| ExerciseVariant::from_seed_token(format)),
                    ),
                    _ => false,
                });
        let mut text_ai = false;
        for id in saved.exercise_configurations.keys() {
            let plan = ExerciseMaterialPlan::for_saved_session(id, saved.sentences.is_some(), saved.builder_sentences.is_some())
                .map_err(|_| SessionPreparationError::UnsupportedSession)?;
            text_ai |= plan.requires_text_ai();
        }
        let quiz_images = saved
            .exercise_configurations
            .values()
            .any(|config| match config {
                ExerciseConfiguration::MultipleChoice(options) => options
                    .formats
                    .iter()
                    .filter_map(|token| ExerciseVariant::from_seed_token(token))
                    .any(ExerciseVariant::needs_image),
                _ => false,
            });
        Ok(Self {
            text_ai,
            waveform,
            quiz_images,
        })
    }
}
