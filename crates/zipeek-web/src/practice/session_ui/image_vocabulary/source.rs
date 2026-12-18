use zipeek_services::practice::PracticeRepository;
use zipeek_exercises::practice_draft::{HskBand,DictionaryFilters};

use std::collections::{BTreeSet, HashMap};

use zipeek_core::WordId;
use zipeek_exercises::image_questions::VisualWord;


use zipeek_application::practice::*;
use zipeek_services::practice::VocabularySelection;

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

    pub async fn load(&self, practice:&PracticeRepository,seed:u64)->Result<Vec<VisualWord>,String> {
        let selection=match self {
            Self::Invalid(message)=>return Err(message.clone()),
            Self::Composed(selection)=>selection.clone(),
            Self::Hsk { standard,level }=>VocabularySelection::Dictionary(DictionaryFilters {
                hsk:BTreeSet::from([HskBand::new(*standard,*level).map_err(|_|"Invalid HSK band".to_owned())?]),
                categories:BTreeSet::new(),parts_of_speech:BTreeSet::new(),
            }),
            Self::Filters(encoded)=>VocabularySelection::Dictionary(decode_vocabulary_filter(encoded)?),
            Self::WordSet(ids)=>{
                if ids.is_empty() { return Err("The selected Word Set contains no words".into()); }
                VocabularySelection::Words(ids.iter().map(|id|WordId::try_from(i64::from(*id)).map_err(|error|error.to_string())).collect::<Result<BTreeSet<_>,_>>()?)
            }
        };
        Ok(selection.quiz_candidates(practice,seed,true).await.map_err(|error|error.to_string())?.into_iter().map(|word|word.into_visual_word()).collect())
    }
}
