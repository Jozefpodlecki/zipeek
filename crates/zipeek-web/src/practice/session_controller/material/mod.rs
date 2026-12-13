mod sentences;
mod vocabulary;

use crate::courses::MaterialRepository;
use crate::practice::PracticeRepository;
use crate::practice::recall_review::RecallReviewSource;
use zipeek_services::database::DatabaseService;

use super::{SessionLaunchError, SessionLaunchSpec};
use zipeek_application::practice::MaterialResolution;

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
    ) -> Result<MaterialResolution, SessionLaunchError> {
        let mut material = self.inspect_vocabulary(spec).await?;
        material.sentences = sentences::resolve(&self.database, spec.draft()).await?;
        sentences::resolve_builder(&self.database, spec.draft(), &mut material).await?;
        Ok(material)
    }

    pub async fn resolve(
        &self,
        spec: &SessionLaunchSpec,
    ) -> Result<MaterialResolution, SessionLaunchError> {
        let material = self.inspect(spec).await?;
        if let Some(error) = material.failures.first() {
            return Err(SessionLaunchError::MaterialValidation(error.clone()));
        }
        Ok(material)
    }
}
