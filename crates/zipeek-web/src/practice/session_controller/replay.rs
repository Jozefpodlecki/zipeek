use zipeek_application::practice::session::{PracticeSession, PracticeSessionId};
use zipeek_application::practice::{ExerciseConfiguration};
use crate::shared::randomness::random_seed;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::material::ExerciseMaterialPlan;

use super::finalization::SessionFinalizer;
use super::preflight::{CapabilityPreflight, needs_waveform};
use super::SessionLaunchError;

#[derive(Clone)]
pub struct SessionReplayer {
    preflight: CapabilityPreflight,
    finalizer: SessionFinalizer,
}

impl SessionReplayer {
    pub(super) fn new(preflight: CapabilityPreflight, finalizer: SessionFinalizer) -> Self {
        Self { preflight, finalizer }
    }

    pub async fn replay(&self, saved: &PracticeSession) -> Result<PracticeSessionId, SessionLaunchError> {
        saved.validate().map_err(SessionLaunchError::InvalidSession)?;
        if !saved.is_completed() {
            return Err(SessionLaunchError::UnsupportedSession);
        }
        let preferences = self.finalizer.capture()?;
        let waveform = saved.exercise_configurations.values().any(|configuration| match configuration {
            ExerciseConfiguration::Matching(options) => needs_waveform(options.formats.iter().filter_map(|format| ExerciseVariant::from_seed_token(format))),
            _ => false,
        });
        let mut requires_ai = false;
        for id in saved.exercise_configurations.keys() {
            let plan = ExerciseMaterialPlan::for_saved_session(id, saved.sentences.is_some())
                .map_err(|_| SessionLaunchError::UnsupportedSession)?;
            requires_ai |= plan.requires_text_ai();
        }
        self.preflight.check(requires_ai, waveform).await?;
        let seed = random_seed().map_err(SessionLaunchError::Randomness)?;
        let session = saved.replay(PracticeSessionId::generate(), seed).map_err(SessionLaunchError::Preparation)?;
        self.finalizer.persist(session, preferences).await
    }
}
