use uuid::Uuid;
use crate::app::exercise_is_registered;
use zipeek_services::dictionary::Database;
use zipeek_application::practice::session::PracticeSessionId;

use super::finalization::SessionFinalizer;
use super::material::MaterialResolver;
use super::preflight::CapabilityPreflight;
use super::{SessionLaunchError, SessionLaunchSpec};

#[derive(Clone)]
pub struct SessionLauncher {
    database: Database,
    preflight: CapabilityPreflight,
    materials: MaterialResolver,
    finalizer: SessionFinalizer,
}

impl SessionLauncher {
    pub(super) fn new(
        database: Database,
        preflight: CapabilityPreflight,
        materials: MaterialResolver,
        finalizer: SessionFinalizer,
    ) -> Self {
        Self {
            database,
            preflight,
            materials,
            finalizer,
        }
    }

    pub async fn launch(
        &self,
        spec: &SessionLaunchSpec,
    ) -> Result<PracticeSessionId, SessionLaunchError> {
        if let Some(code) = spec.draft().exercise_ids.iter()
            .find(|code| !exercise_is_registered(&self.database, code))
        {
            return Err(SessionLaunchError::UnregisteredExercise(code.to_owned()));
        }
        spec.validate_catalogue(&self.database)?;
        let preferences = self.finalizer.capture()?;
        let requirements = spec.request().requirements(self.database.exercise_definitions())?;
        self.preflight.check(&requirements).await?;
        let material = self.materials.resolve(spec, &requirements).await?;
        let uuid = Uuid::now_v7();
        let seed = u64::from_le_bytes(uuid.as_bytes()[..8].try_into().expect("eight UUID bytes"));
        let id = PracticeSessionId::try_from(uuid).map_err(SessionLaunchError::Preparation)?;
        let session = spec.request().prepare(id, seed, material.vocabulary, material.sentences, material.builder_sentences)?;
        self.finalizer.persist(session, preferences).await
    }
}
