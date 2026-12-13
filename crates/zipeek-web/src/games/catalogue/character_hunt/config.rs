use std::collections::HashMap;

use zipeek_exercises::character_hunt::Difficulty;
use zipeek_application::practice::SessionVocabulary;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HuntConfig {
    pub difficulty: Difficulty,
    pub rounds: Option<u16>,
    pub vocabulary: VocabularySource,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VocabularySource {
    WordSet(Vec<i32>),
    Hsk { standard: u8, level: u8 },
    Filters(String),
    Composed(SessionVocabulary),
    Invalid(String),
}

impl HuntConfig {
    pub fn from_query(params: &HashMap<String, String>) -> Self {
        let difficulty = params
            .get("difficulty")
            .and_then(|value| Difficulty::parse(value))
            .unwrap_or_default();
        let rounds = params
            .get("rounds")
            .and_then(|value| value.parse::<u16>().ok())
            .filter(|count| *count > 0);
        let vocabulary = if params.contains_key("combination") {
            match SessionVocabulary::from_query(params) {
                Ok(source) if source.composition().is_some() => VocabularySource::Composed(source),
                _ => VocabularySource::Invalid("Invalid composed vocabulary".into()),
            }
        } else if let Some(ids) = params.get("set_ids") {
            VocabularySource::WordSet(
                ids.split(',')
                    .map(str::trim)
                    .map(str::parse::<i32>)
                    .collect::<Result<Vec<_>, _>>()
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|id| *id > 0)
                    .collect(),
            )
        } else {
            match params.get("source").map(String::as_str) {
                None | Some("hsk") => VocabularySource::Hsk {
                    standard: params
                        .get("standard")
                        .and_then(|value| value.parse::<u8>().ok())
                        .unwrap_or(3),
                    level: params
                        .get("level")
                        .and_then(|value| value.parse::<u8>().ok())
                        .unwrap_or(1),
                },
                Some(filters) => VocabularySource::Filters(filters.to_owned()),
            }
        };
        Self {
            difficulty,
            rounds,
            vocabulary,
        }
    }
}
