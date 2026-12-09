use std::collections::{BTreeSet, HashMap};

use thiserror::Error;
use zipeek_core::{Word, WordId};
use zipeek_exercises::practice_draft::DictionaryFilters;

use crate::platform::database::queries::DbError;
use crate::practice::{PracticeRepository, PracticeSession, decode_vocabulary_filter};

use super::distinct_eligible_words;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VocabularySelection {
    Words(BTreeSet<WordId>),
    Dictionary(DictionaryFilters),
}

#[derive(Debug, Error)]
pub enum VocabularySelectionError {
    #[error("Select one vocabulary source")]
    Ambiguous,
    #[error("Choose a vocabulary source in Practice setup")]
    Missing,
    #[error("The selected Word Set is empty")]
    Empty,
    #[error("The selected Word Set exceeds the practice limit")]
    TooLarge,
    #[error("Invalid Word Set identifier")]
    InvalidId,
    #[error("Invalid vocabulary filters: {0}")]
    Filters(String),
}

impl VocabularySelection {
    pub fn from_session(session: &PracticeSession) -> Result<Self, VocabularySelectionError> {
        Self::decode(
            session.vocabulary.get("set_ids").map(String::as_str),
            session.vocabulary.get("source").map(String::as_str),
        )
    }

    pub fn from_query(query: &HashMap<String, String>) -> Result<Self, VocabularySelectionError> {
        Self::decode(
            query.get("set_ids").map(String::as_str),
            query.get("source").map(String::as_str),
        )
    }

    fn decode(ids: Option<&str>, filters: Option<&str>) -> Result<Self, VocabularySelectionError> {
        match (ids, filters) {
            (Some(_), Some(_)) => Err(VocabularySelectionError::Ambiguous),
            (None, None) => Err(VocabularySelectionError::Missing),
            (Some(ids), None) => {
                if ids.is_empty() {
                    return Err(VocabularySelectionError::Empty);
                }
                if ids.len() > 16_384 {
                    return Err(VocabularySelectionError::TooLarge);
                }
                let ids = ids
                    .split(',')
                    .map(|id| {
                        let id = id
                            .parse::<i64>()
                            .map_err(|_| VocabularySelectionError::InvalidId)?;
                        WordId::try_from(id).map_err(|_| VocabularySelectionError::InvalidId)
                    })
                    .collect::<Result<BTreeSet<_>, _>>()?;
                if ids.len() > 1_000 {
                    return Err(VocabularySelectionError::TooLarge);
                }
                Ok(Self::Words(ids))
            }
            (None, Some(filters)) => decode_vocabulary_filter(filters)
                .map(Self::Dictionary)
                .map_err(VocabularySelectionError::Filters),
        }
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
