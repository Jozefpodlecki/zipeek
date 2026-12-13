use crate::practice::PracticeRepository;
use zipeek_exercises::practice_draft::HskBand;

use std::collections::{BTreeSet, HashMap};

use zipeek_core::{Word, WordId};

use crate::dictionary::WordQueryService;
use zipeek_application::practice::{SessionVocabulary, decode_vocabulary_filter};
use crate::practice::session_ui::vocabulary_exercises::VocabularySelection;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageSource {
    Hsk { standard: u8, level: u8 },
    Filters(String),
    WordSet(Vec<i32>),
    Composed(VocabularySelection),
    Invalid(String),
}

impl ImageSource {
    pub fn from_query(query: &HashMap<String, String>) -> Self {
        if query.contains_key("combination") {
            return match SessionVocabulary::from_query(query) {
                Ok(vocabulary) if vocabulary.composition().is_some() => match VocabularySelection::from_vocabulary(&vocabulary) {
                    Ok(selection) => Self::Composed(selection),
                    Err(error) => Self::Invalid(error.to_string()),
                },
                _ => Self::Invalid("Invalid composed vocabulary".into()),
            };
        }
        if query.contains_key("set_ids") && query.contains_key("source") {
            return Self::Invalid("Select one vocabulary source".to_owned());
        }
        if let Some(raw) = query.get("set_ids") {
            if raw.is_empty() || raw.len() > 16_384 {
                return Self::Invalid("Invalid Word Set selection".to_owned());
            }
            let ids = raw
                .split(',')
                .map(str::parse::<i32>)
                .collect::<Result<Vec<_>, _>>();
            return match ids {
                Ok(ids) if ids.len() <= 1_000 && ids.iter().all(|id| *id > 0) => Self::WordSet(ids),
                _ => Self::Invalid("Invalid Word Set identifiers".to_owned()),
            };
        }
        if let Some(value) = query.get("source") {
            return if value.starts_with("filters:") {
                Self::Filters(value.clone())
            } else {
                Self::Invalid("Invalid vocabulary source".to_owned())
            };
        }
        let standard = match query.get("standard") {
            Some(raw) => match raw.parse::<u8>() {
                Ok(value) => value,
                Err(_) => return Self::Invalid("Invalid HSK standard".to_owned()),
            },
            None => 3,
        };
        let level = match query.get("level") {
            Some(raw) => match raw.parse::<u8>() {
                Ok(value) => value,
                Err(_) => return Self::Invalid("Invalid HSK level".to_owned()),
            },
            None => 1,
        };
        if HskBand::new(standard, level).is_err() {
            return Self::Invalid("Unsupported HSK level".to_owned());
        }
        Self::Hsk { standard, level }
    }

    pub async fn load(
        &self,
        words: &WordQueryService,
        practice: &PracticeRepository,
    ) -> Result<Vec<Word>, String> {
        if let Self::Invalid(message) = self {
            return Err(message.clone());
        }
        match self {
            Self::Invalid(message) => Err(message.clone()),
            Self::Composed(selection) => selection.load(practice, false).await.map_err(|error| error.to_string()),
            Self::Hsk { standard, level } => words
                .game_words_for_hsk(*standard, *level)
                .await
                .map_err(|error| error.to_string()),
            Self::Filters(encoded) => {
                let filters = decode_vocabulary_filter(encoded)?;
                practice
                    .practice_eligible_words_for_filters(&filters, 128)
                    .await
                    .map_err(|error| error.to_string())
            }
            Self::WordSet(ids) => {
                if ids.is_empty() {
                    return Err("The selected Word Set contains no words".to_owned());
                }
                let ids = ids
                    .iter()
                    .map(|id| WordId::try_from(i64::from(*id)).map_err(|error| error.to_string()))
                    .collect::<Result<BTreeSet<_>, _>>()?;
                practice
                    .practice_eligible_words_by_ids(&ids)
                    .await
                    .map_err(|error| error.to_string())
            }
        }
    }
}
