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
}

impl SessionRequirements {
    pub(super) fn for_launch(draft: &PracticeDraft, plan: &MaterialPlan) -> Self {
        Self {
            text_ai: plan.requires_text_ai(),
            waveform: needs_waveform(draft.active_formats()),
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
                    _ => false,
                });
        let mut text_ai = false;
        for id in saved.exercise_configurations.keys() {
            let plan = ExerciseMaterialPlan::for_saved_session(id, saved.sentences.is_some())
                .map_err(|_| SessionPreparationError::UnsupportedSession)?;
            text_ai |= plan.requires_text_ai();
        }
        Ok(Self { text_ai, waveform })
    }
}
