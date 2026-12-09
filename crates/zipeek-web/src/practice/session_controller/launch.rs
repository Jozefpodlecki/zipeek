use uuid::Uuid;
use zipeek_application::practice::session::{PracticeSession, PracticeSessionId};

use super::configuration::configure;
use super::finalization::SessionFinalizer;
use super::material::MaterialResolver;
use super::preflight::{CapabilityPreflight, needs_waveform};
use super::{SessionLaunchError, SessionLaunchSpec};

#[derive(Clone)]
pub struct SessionLauncher {
    preflight: CapabilityPreflight,
    materials: MaterialResolver,
    finalizer: SessionFinalizer,
}

impl SessionLauncher {
    pub(super) fn new(preflight: CapabilityPreflight, materials: MaterialResolver, finalizer: SessionFinalizer) -> Self {
        Self { preflight, materials, finalizer }
    }

    pub async fn launch(&self, spec: &SessionLaunchSpec) -> Result<PracticeSessionId, SessionLaunchError> {
        let preferences = self.finalizer.capture()?;
        let draft = spec.draft();
        self.preflight.check(spec.plan().requires_text_ai(), needs_waveform(draft.active_formats())).await?;
        let (vocabulary, sentences) = self.materials.resolve(spec).await?;
        let uuid = Uuid::now_v7();
        let seed = u64::from_le_bytes(uuid.as_bytes()[..8].try_into().expect("eight UUID bytes"));
        let id = PracticeSessionId::try_from(uuid).map_err(SessionLaunchError::Preparation)?;
        let mut session = PracticeSession::new(id, &draft.exercise_ids, spec.rounds(), seed, vocabulary).map_err(SessionLaunchError::Preparation)?;
        session.sentences = sentences;
        configure(&mut session, spec)?;
        self.finalizer.persist(session, preferences).await
    }
}
