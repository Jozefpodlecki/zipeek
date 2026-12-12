use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zipeek_core::{WordId, WordIdError};
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_exercises::practice_draft::DictionaryFilters;

use super::filters::{decode, encode};

#[derive(Debug, Error)]
pub enum SessionVocabularyError {
    #[error("Select exactly one vocabulary source")]
    Ambiguous,
    #[error("Invalid vocabulary filters: {0}")]
    Filters(String),
    #[error("The selected vocabulary is empty")]
    Empty,
    #[error("The selected vocabulary exceeds the Practice snapshot limit")]
    TooLarge,
    #[error("Invalid word identifier")]
    InvalidId,
    #[error(transparent)]
    WordId(#[from] WordIdError),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    try_from = "BTreeMap<String, String>",
    into = "BTreeMap<String, String>"
)]
pub struct SessionVocabulary(VocabularySource);

#[derive(Clone, Debug, PartialEq, Eq)]
enum VocabularySource {
    None,
    Dictionary(DictionaryFilters),
    Snapshot(Vec<WordId>),
}

impl SessionVocabulary {
    pub fn none() -> Self {
        Self(VocabularySource::None)
    }

    pub fn dictionary(filters: DictionaryFilters) -> Result<Self, SessionVocabularyError> {
        let canonical = decode(&encode(&filters)).map_err(SessionVocabularyError::Filters)?;
        if canonical != filters {
            return Err(SessionVocabularyError::Filters(
                "Non-canonical filter values".into(),
            ));
        }
        Ok(Self(VocabularySource::Dictionary(filters)))
    }

    pub fn snapshot(mut ids: Vec<WordId>) -> Result<Self, SessionVocabularyError> {
        if ids.len() > MAX_WORDS {
            return Err(SessionVocabularyError::TooLarge);
        }
        let mut seen = BTreeSet::new();
        ids.retain(|id| seen.insert(*id));
        if ids.is_empty() {
            return Err(SessionVocabularyError::Empty);
        }
        Ok(Self(VocabularySource::Snapshot(ids)))
    }

    pub fn is_empty(&self) -> bool {
        matches!(self.0, VocabularySource::None)
    }

    pub fn filters(&self) -> Option<&DictionaryFilters> {
        match &self.0 {
            VocabularySource::Dictionary(filters) => Some(filters),
            _ => None,
        }
    }

    pub fn words(&self) -> Option<&[WordId]> {
        match &self.0 {
            VocabularySource::Snapshot(ids) => Some(ids),
            _ => None,
        }
    }

    fn entry(&self) -> Option<(&'static str, String)> {
        match &self.0 {
            VocabularySource::None => None,
            VocabularySource::Dictionary(filters) => Some(("source", encode(filters))),
            VocabularySource::Snapshot(ids) => Some((
                "set_ids",
                ids.iter()
                    .map(ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            )),
        }
    }

    pub fn query(&self) -> HashMap<String, String> {
        self.entry()
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect()
    }
}

impl TryFrom<BTreeMap<String, String>> for SessionVocabulary {
    type Error = SessionVocabularyError;

    fn try_from(mut value: BTreeMap<String, String>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Ok(Self::none());
        }
        if value.len() != 1 {
            return Err(SessionVocabularyError::Ambiguous);
        }
        if let Some(filters) = value.remove("source") {
            return Self::dictionary(decode(&filters).map_err(SessionVocabularyError::Filters)?);
        }
        let ids = value
            .remove("set_ids")
            .ok_or(SessionVocabularyError::Ambiguous)?;
        if ids.is_empty() {
            return Err(SessionVocabularyError::Empty);
        }
        if ids.len() > 16_384 {
            return Err(SessionVocabularyError::TooLarge);
        }
        let ids = ids
            .split(',')
            .map(|id| {
                let id = id
                    .parse::<i64>()
                    .map_err(|_| SessionVocabularyError::InvalidId)?;
                WordId::try_from(id).map_err(SessionVocabularyError::from)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Self::snapshot(ids)
    }
}

impl From<SessionVocabulary> for BTreeMap<String, String> {
    fn from(value: SessionVocabulary) -> Self {
        value
            .entry()
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value))
            .collect()
    }
}
