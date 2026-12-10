use std::collections::BTreeSet;
use zipeek_application::practice::SessionVocabulary;
use zipeek_application::practice::session::prepare_acquired_vocabulary;
use zipeek_exercises::practice_draft::VocabularySource;

use super::super::{SessionLaunchError, SessionLaunchSpec};
use super::MaterialResolver;

impl MaterialResolver {
    pub(super) async fn resolve_vocabulary(
        &self,
        spec: &SessionLaunchSpec,
    ) -> Result<SessionVocabulary, SessionLaunchError> {
        let Some(source) = &spec.plan().vocabulary else {
            return Ok(SessionVocabulary::none());
        };
        let ids = match source {
            VocabularySource::Dictionary(filters) => {
                return Ok(SessionVocabulary::dictionary(filters.clone())?);
            }
            VocabularySource::PersonalSet { .. } => spec
                .personal_words()
                .ok_or(SessionLaunchError::MissingWordSet)?
                .to_vec(),
            VocabularySource::RecallReview => self.recall.snapshot().await?,
            VocabularySource::AcquiredSet(id) => {
                let identities = self
                    .materials
                    .acquired_vocabulary_ids(&self.database, id)
                    .await?
                    .into_iter()
                    .collect::<BTreeSet<_>>();
                let eligible = self
                    .practice
                    .practice_eligible_words_by_ids(&identities)
                    .await?;
                return Ok(prepare_acquired_vocabulary(eligible)?);
            }
        };
        Ok(SessionVocabulary::snapshot(ids)?)
    }
}
