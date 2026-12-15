use crate::shared::randomness::random_seed;
use crate::app::unavailable_session_exercise;
use zipeek_services::dictionary::Database;
use zipeek_services::practice::{PracticeRepository, VocabularySelection};
use zipeek_application::practice::session::{
    PracticeSession, PracticeSessionId, SessionReplayRequest,
};

use super::SessionLaunchError;
use super::finalization::SessionFinalizer;
use super::preflight::CapabilityPreflight;

#[derive(Clone)]
pub struct SessionReplayer {
    database: Database,
    preflight: CapabilityPreflight,
    finalizer: SessionFinalizer,
}

impl SessionReplayer {
    pub(super) fn new(database: Database, preflight: CapabilityPreflight, finalizer: SessionFinalizer) -> Self {
        Self {
            database,
            preflight,
            finalizer,
        }
    }

    pub async fn replay(
        &self,
        saved: &PracticeSession,
    ) -> Result<PracticeSessionId, SessionLaunchError> {
        if let Some(code) = unavailable_session_exercise(&self.database, saved) {
            return Err(SessionLaunchError::UnregisteredExercise(code.to_owned()));
        }
        saved.validate_catalogue_configurations(self.database.exercise_definitions())?;
        let request = SessionReplayRequest::new(saved)?;
        let preferences = self.finalizer.capture()?;
        let requirements = request.requirements(self.database.exercise_definitions())?;
        self.preflight.check(&requirements).await?;
        if !requirements.graphics().is_empty() {
            let repository = PracticeRepository::new(&self.database);
            let selection = VocabularySelection::from_session(saved)?;
            let words = selection.load_for_quiz(&repository).await?;
            for coverage in repository.graphic_material_coverage(&words, &requirements).await? {
                coverage.validate()?;
            }
        }
        let seed = random_seed().map_err(SessionLaunchError::Randomness)?;
        let session = request.prepare(PracticeSessionId::generate(), seed)?;
        self.finalizer.persist(session, preferences).await
    }
}
