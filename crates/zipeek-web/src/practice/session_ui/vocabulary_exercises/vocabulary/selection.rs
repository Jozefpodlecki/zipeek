use std::collections::{BTreeMap, BTreeSet, HashMap};

use thiserror::Error;
use zipeek_core::{Word, WordId};
use zipeek_exercises::practice_draft::DictionaryFilters;

use zipeek_services::dictionary::DbError;
use crate::practice::{PracticeRepository};
use zipeek_application::practice::session::{PracticeSession};
use zipeek_application::practice::{SessionVocabulary, SessionVocabularyError};

use zipeek_exercises::vocabulary_round::distinct_eligible_words;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VocabularySelection {
    Words(BTreeSet<WordId>),
    Dictionary(DictionaryFilters),
}

#[derive(Debug, Error)]
pub enum VocabularySelectionError {
    #[error("Choose a vocabulary source in Practice setup")]
    Missing,
    #[error(transparent)]
    Source(#[from] SessionVocabularyError),
}

impl VocabularySelection {
    pub fn from_session(session: &PracticeSession) -> Result<Self, VocabularySelectionError> {
        Self::from_vocabulary(&session.vocabulary)
    }

    fn from_vocabulary(vocabulary: &SessionVocabulary) -> Result<Self, VocabularySelectionError> {
        if let Some(filters) = vocabulary.filters() {
            Ok(Self::Dictionary(filters.clone()))
        } else if let Some(words) = vocabulary.words() {
            Ok(Self::Words(words.iter().copied().collect()))
        } else {
            Err(VocabularySelectionError::Missing)
        }
    }

    pub fn from_query(query: &HashMap<String, String>) -> Result<Self, VocabularySelectionError> {
        let source: BTreeMap<String, String> = ["source", "set_ids"]
            .into_iter()
            .filter_map(|key| query.get(key).map(|value| (key.to_owned(), value.clone())))
            .collect();
        Self::from_vocabulary(&SessionVocabulary::try_from(source)?)
    }

    pub fn filters(&self) -> Option<&DictionaryFilters> {
        match self {
            Self::Dictionary(filters) => Some(filters),
            Self::Words(_) => None,
        }
    }

    pub async fn load_for_quiz(
        &self,
        repository: &PracticeRepository,
    ) -> Result<Vec<Word>, DbError> {
        match self {
            Self::Words(ids) => repository.practice_eligible_words_by_ids(ids).await,
            Self::Dictionary(filters) => {
                repository
                    .practice_eligible_words_for_filters(filters, 128)
                    .await
            }
        }
    }

    pub async fn load(
        &self,
        repository: &PracticeRepository,
        unique_meanings: bool,
    ) -> Result<Vec<Word>, DbError> {
        let words = match self {
            Self::Words(ids) => repository.practice_eligible_words_by_ids(ids).await?,
            Self::Dictionary(filters) => {
                repository
                    .practice_eligible_words_for_filters(filters, 128)
                    .await?
            }
        };
        Ok(distinct_eligible_words(words, unique_meanings))
    }
}
