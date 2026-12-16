use super::{PracticeSession, PracticeSessionId, SessionPreparationError, SessionRequirements};

pub struct SessionReplayRequest<'a> {
    saved: &'a PracticeSession,
}

impl<'a> SessionReplayRequest<'a> {
    pub fn new(saved: &'a PracticeSession) -> Result<Self, SessionPreparationError> {
        saved
            .validate()
            .map_err(SessionPreparationError::InvalidSession)?;
        if !saved.is_completed() {
            return Err(SessionPreparationError::UnsupportedSession);
        }
        Ok(Self { saved })
    }

    pub fn requirements(&self, catalogue: &[zipeek_db::practice::ExerciseDefinitionRecord]) -> Result<SessionRequirements, super::CatalogueRequirementsError> {
        SessionRequirements::for_saved_session(self.saved, catalogue)
    }

    pub fn prepare(
        &self,
        id: PracticeSessionId,
        seed: u64,
    ) -> Result<PracticeSession, SessionPreparationError> {
        self.saved
            .replay(id, seed)
            .map_err(SessionPreparationError::Preparation)
    }
}
