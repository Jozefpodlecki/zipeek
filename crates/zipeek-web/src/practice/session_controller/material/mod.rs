mod sentences;
mod vocabulary;

use crate::courses::MaterialRepository;
use crate::practice::PracticeRepository;
use crate::practice::recall_review::RecallReviewSource;
use zipeek_services::database::DatabaseService;

use super::{SessionLaunchError, SessionLaunchSpec};
use zipeek_application::practice::{SentenceSnapshot, SessionVocabulary};

#[derive(Clone)]
pub(super) struct MaterialResolver {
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

    pub async fn resolve(
        &self,
        spec: &SessionLaunchSpec,
    ) -> Result<(SessionVocabulary, Option<SentenceSnapshot>), SessionLaunchError> {
        let vocabulary = self.resolve_vocabulary(spec).await?;
        let sentences = sentences::resolve(&self.database, spec.draft()).await?;
        Ok((vocabulary, sentences))
    }
}
