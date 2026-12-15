mod sentences;
mod vocabulary;

use crate::courses::MaterialRepository;
use zipeek_services::practice::PracticeRepository;
use crate::practice::recall_review::RecallReviewSource;
use zipeek_services::database::DatabaseService;

use super::{SessionLaunchError, SessionLaunchSpec};
use zipeek_application::practice::MaterialResolution;
use zipeek_application::practice::session::SessionRequirements;

#[derive(Clone)]
pub struct MaterialResolver {
    recall: RecallReviewSource,
    database: DatabaseService,
    materials: MaterialRepository,
    practice: PracticeRepository,
}

impl MaterialResolver {
    pub fn new(
        recall: RecallReviewSource,
        database: DatabaseService,
        materials: MaterialRepository,
        practice: PracticeRepository,
    ) -> Self {
        Self {
            recall,
            database,
            materials,
            practice,
        }
    }

    pub async fn inspect(
        &self,
        spec: &SessionLaunchSpec,
        requirements: &SessionRequirements,
    ) -> Result<MaterialResolution, SessionLaunchError> {
        let mut material = self.inspect_vocabulary(spec, requirements).await?;
        material.sentences = sentences::resolve(&self.database, spec.draft()).await?;
        sentences::resolve_builder(&self.database, spec.draft(), &mut material).await?;
        Ok(material)
    }

    pub async fn resolve(
        &self,
        spec: &SessionLaunchSpec,
        requirements: &SessionRequirements,
    ) -> Result<MaterialResolution, SessionLaunchError> {
        let material = self.inspect(spec, requirements).await?;
        if let Some(error) = material.failures.first() {
            return Err(SessionLaunchError::MaterialValidation(error.clone()));
        }
        Ok(material)
    }
}
