use crate::shared::randomness::random_seed;
use zipeek_application::practice::session::{
    PracticeSession, PracticeSessionId, SessionReplayRequest,
};

use super::SessionLaunchError;
use super::finalization::SessionFinalizer;
use super::preflight::CapabilityPreflight;

#[derive(Clone)]
pub struct SessionReplayer {
    preflight: CapabilityPreflight,
    finalizer: SessionFinalizer,
}

impl SessionReplayer {
    pub(super) fn new(preflight: CapabilityPreflight, finalizer: SessionFinalizer) -> Self {
        Self {
            preflight,
            finalizer,
        }
    }

    pub async fn replay(
        &self,
        saved: &PracticeSession,
    ) -> Result<PracticeSessionId, SessionLaunchError> {
        let request = SessionReplayRequest::new(saved)?;
        let preferences = self.finalizer.capture()?;
        self.preflight.check(request.requirements()?).await?;
        let seed = random_seed().map_err(SessionLaunchError::Randomness)?;
        let session = request.prepare(PracticeSessionId::generate(), seed)?;
        self.finalizer.persist(session, preferences).await
    }
}
