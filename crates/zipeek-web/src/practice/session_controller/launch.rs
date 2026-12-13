use uuid::Uuid;
use zipeek_application::practice::session::PracticeSessionId;

use super::finalization::SessionFinalizer;
use super::material::MaterialResolver;
use super::preflight::CapabilityPreflight;
use super::{SessionLaunchError, SessionLaunchSpec};

#[derive(Clone)]
pub struct SessionLauncher {
    preflight: CapabilityPreflight,
    materials: MaterialResolver,
    finalizer: SessionFinalizer,
}

impl SessionLauncher {
    pub(super) fn new(
        preflight: CapabilityPreflight,
        materials: MaterialResolver,
        finalizer: SessionFinalizer,
    ) -> Self {
        Self {
            preflight,
            materials,
            finalizer,
        }
    }

    pub async fn launch(
        &self,
        spec: &SessionLaunchSpec,
    ) -> Result<PracticeSessionId, SessionLaunchError> {
        let preferences = self.finalizer.capture()?;
        self.preflight.check(spec.request().requirements()).await?;
        let material = self.materials.resolve(spec).await?;
        let uuid = Uuid::now_v7();
        let seed = u64::from_le_bytes(uuid.as_bytes()[..8].try_into().expect("eight UUID bytes"));
        let id = PracticeSessionId::try_from(uuid).map_err(SessionLaunchError::Preparation)?;
        let session = spec.request().prepare(id, seed, material.vocabulary, material.sentences, material.builder_sentences)?;
        self.finalizer.persist(session, preferences).await
    }
}
