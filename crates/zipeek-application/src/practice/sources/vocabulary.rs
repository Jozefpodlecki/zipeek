use std::collections::{BTreeMap, BTreeSet, HashMap};

use serde::{Deserialize, Serialize};
use thiserror::Error;
use zipeek_core::{WordId, WordIdError};
use zipeek_db::word_sets::MAX_WORDS;
use zipeek_exercises::material::PracticeMaterial;
use zipeek_exercises::practice_draft::{
    DictionaryFilters, VocabularyCombination, VocabularyMaterial,
    VocabularySource as DraftVocabularySource,
};

use super::filters::{decode, encode};

#[derive(Debug, Error)]
pub enum SessionVocabularyError {
    #[error("Invalid or ambiguous vocabulary sources")]
    Ambiguous,
    #[error("Invalid vocabulary filters: {0}")]
    Filters(String),
    #[error("The selected vocabulary is empty")]
    Empty,
    #[error(
        "Selected collections and individual words exceed the 1,000-word Practice snapshot limit"
    )]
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
    Composed {
        filters: DictionaryFilters,
        words: Vec<WordId>,
        combination: VocabularyCombination,
    },
}

fn validate_filters(filters: &DictionaryFilters) -> Result<(), SessionVocabularyError> {
    let canonical = decode(&encode(filters)).map_err(SessionVocabularyError::Filters)?;
    if &canonical != filters {
        return Err(SessionVocabularyError::Filters(
            "Non-canonical filter values".into(),
        ));
    }
    Ok(())
}

fn validate_words(mut ids: Vec<WordId>) -> Result<Vec<WordId>, SessionVocabularyError> {
    let mut seen = BTreeSet::new();
    ids.retain(|id| seen.insert(*id));
    if ids.len() > MAX_WORDS {
        return Err(SessionVocabularyError::TooLarge);
    }
    if ids.is_empty() {
        return Err(SessionVocabularyError::Empty);
    }
    Ok(ids)
}

fn decode_words(raw: &str) -> Result<Vec<WordId>, SessionVocabularyError> {
    if raw.is_empty() {
        return Err(SessionVocabularyError::Empty);
    }
    if raw.len() > 16_384 || raw.split(',').count() > MAX_WORDS {
        return Err(SessionVocabularyError::TooLarge);
    }
    raw.split(',')
        .map(|id| {
            let id = id
                .parse::<i64>()
                .map_err(|_| SessionVocabularyError::InvalidId)?;
            WordId::try_from(id).map_err(SessionVocabularyError::from)
        })
        .collect()
}

fn encode_words(ids: &[WordId]) -> String {
    ids.iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

impl SessionVocabulary {
    pub fn material(&self) -> PracticeMaterial {
        let vocabulary = match &self.0 {
            VocabularySource::None => {
                DraftVocabularySource::Composed(VocabularyMaterial::default())
            }
            VocabularySource::Dictionary(filters) => {
                DraftVocabularySource::Dictionary(filters.clone())
            }
            VocabularySource::Snapshot(words) => {
                DraftVocabularySource::Composed(VocabularyMaterial {
                    individual_words: words.iter().copied().collect(),
                    ..Default::default()
                })
            }
            VocabularySource::Composed {
                filters,
                words,
                combination,
            } => DraftVocabularySource::Composed(VocabularyMaterial {
                dictionary: Some(filters.clone()),
                individual_words: words.iter().copied().collect(),
                combination: *combination,
                ..Default::default()
            }),
        };
        PracticeMaterial {
            vocabulary,
            ..Default::default()
        }
    }

    pub fn none() -> Self {
        Self(VocabularySource::None)
    }

    pub fn dictionary(filters: DictionaryFilters) -> Result<Self, SessionVocabularyError> {
        validate_filters(&filters)?;
        Ok(Self(VocabularySource::Dictionary(filters)))
    }

    pub fn snapshot(ids: Vec<WordId>) -> Result<Self, SessionVocabularyError> {
        Ok(Self(VocabularySource::Snapshot(validate_words(ids)?)))
    }

    pub fn composed(
        filters: DictionaryFilters,
        words: Vec<WordId>,
        combination: VocabularyCombination,
    ) -> Result<Self, SessionVocabularyError> {
        validate_filters(&filters)?;
        Ok(Self(VocabularySource::Composed {
            filters,
            words: validate_words(words)?,
            combination,
        }))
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

    pub fn composition(&self) -> Option<(&DictionaryFilters, &[WordId], VocabularyCombination)> {
        match &self.0 {
            VocabularySource::Composed {
                filters,
                words,
                combination,
            } => Some((filters, words, *combination)),
            _ => None,
        }
    }

    pub fn query(&self) -> HashMap<String, String> {
        match &self.0 {
            VocabularySource::None => HashMap::new(),
            VocabularySource::Dictionary(filters) => [("source".into(), encode(filters))].into(),
            VocabularySource::Snapshot(ids) => [("set_ids".into(), encode_words(ids))].into(),
            VocabularySource::Composed {
                filters,
                words,
                combination,
            } => [
                ("source".into(), encode(filters)),
                ("set_ids".into(), encode_words(words)),
                (
                    "combination".into(),
                    match combination {
                        VocabularyCombination::Union => "union",
                        VocabularyCombination::FilterCollections => "filter_collections",
                    }
                    .into(),
                ),
            ]
            .into(),
        }
    }

    pub fn from_query(query: &HashMap<String, String>) -> Result<Self, SessionVocabularyError> {
        let fields = ["source", "set_ids", "combination"]
            .into_iter()
            .filter_map(|key| query.get(key).map(|value| (key.to_owned(), value.clone())))
            .collect::<BTreeMap<_, _>>();
        Self::try_from(fields)
    }
}

impl TryFrom<BTreeMap<String, String>> for SessionVocabulary {
    type Error = SessionVocabularyError;

    fn try_from(mut value: BTreeMap<String, String>) -> Result<Self, Self::Error> {
        if value.is_empty() {
            return Ok(Self::none());
        }
        if value.len() == 3 {
            let combination = match value.remove("combination").as_deref() {
                Some("union") => VocabularyCombination::Union,
                Some("filter_collections") => VocabularyCombination::FilterCollections,
                _ => return Err(SessionVocabularyError::Ambiguous),
            };
            let filters = value
                .remove("source")
                .ok_or(SessionVocabularyError::Ambiguous)?;
            let words = value
                .remove("set_ids")
                .ok_or(SessionVocabularyError::Ambiguous)?;
            return Self::composed(
                decode(&filters).map_err(SessionVocabularyError::Filters)?,
                decode_words(&words)?,
                combination,
            );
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
        Self::snapshot(decode_words(&ids)?)
    }
}

impl From<SessionVocabulary> for BTreeMap<String, String> {
    fn from(value: SessionVocabulary) -> Self {
        value.query().into_iter().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{SessionVocabulary, SessionVocabularyError};
    use std::collections::BTreeMap;
    use zipeek_core::WordId;
    use zipeek_exercises::practice_draft::{DictionaryFilters, VocabularyCombination};

    #[test]
    fn composed_vocabulary_retains_filters_and_deduplicates_members() {
        let id = WordId::try_from(42).unwrap();
        for policy in [
            VocabularyCombination::Union,
            VocabularyCombination::FilterCollections,
        ] {
            let material =
                SessionVocabulary::composed(DictionaryFilters::default(), vec![id, id], policy)
                    .unwrap();
            let encoded = serde_json::to_string(&material).unwrap();
            let decoded: SessionVocabulary = serde_json::from_str(&encoded).unwrap();
            assert_eq!(decoded, material);
            assert_eq!(decoded.composition().unwrap().1, &[id]);
            assert_eq!(
                SessionVocabulary::from_query(&material.query()).unwrap(),
                material
            );
        }
    }

    #[test]
    fn mixed_legacy_fields_without_policy_remain_invalid() {
        let fields = BTreeMap::from([
            ("source".into(), "filters:3.1||".into()),
            ("set_ids".into(), "42".into()),
        ]);
        assert!(matches!(
            SessionVocabulary::try_from(fields),
            Err(SessionVocabularyError::Ambiguous)
        ));
    }
}
