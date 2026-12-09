use std::collections::BTreeSet;
use crate::practice::session_store::SessionVocabulary;
use crate::word_sets::MIN_PRACTICE_WORDS;
use zipeek_exercises::practice_draft::VocabularySource;

use super::MaterialResolver;
use super::super::{SessionLaunchError, SessionLaunchSpec};

impl MaterialResolver {
    pub(super) async fn resolve_vocabulary(&self, spec: &SessionLaunchSpec) -> Result<SessionVocabulary, SessionLaunchError> {
        let Some(source) = &spec.plan().vocabulary else {
            return Ok(SessionVocabulary::none());
        };
        let ids = match source {
            VocabularySource::Dictionary(filters) => return Ok(SessionVocabulary::dictionary(filters.clone())?),
            VocabularySource::PersonalSet { .. } => spec.personal_words().ok_or(SessionLaunchError::MissingWordSet)?.to_vec(),
            VocabularySource::RecallReview => self.recall.snapshot().await?,
            VocabularySource::AcquiredSet(id) => {
                let identities = self.materials.acquired_vocabulary_ids(&self.database, id).await?.into_iter().collect::<BTreeSet<_>>();
                let eligible = self.practice.practice_eligible_words_by_ids(&identities).await?;
                let ids = eligible.into_iter().filter(|word| !word.simplified.trim().is_empty() && !word.pinyin.trim().is_empty()).map(|word| word.id).collect::<Vec<_>>();
                if ids.len() < MIN_PRACTICE_WORDS {
                    return Err(SessionLaunchError::AcquiredVocabulary("Not enough words in the collection".into()));
                }
                ids
            }
        };
        Ok(SessionVocabulary::snapshot(ids)?)
    }
}
