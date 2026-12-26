use serde::Deserialize;
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use zipeek_ai_protocol::sentence_analysis::VocabularyObservation;

use zipeek_db::dictionary::MeaningSelection;

use crate::dictionary::DbError;

use super::DictionaryRepository;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SentenceDictionaryEntry {
    pub id: i32,
    pub simplified: String,
    pub traditional: Option<String>,
    pub pinyin: String,
    pub english: Option<String>,
    pub hsk2_level: Option<i32>,
    pub hsk3_level: Option<i32>,
    pub frequency: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedVocabulary {
    pub observation: VocabularyObservation,
    pub dictionary: Option<SentenceDictionaryEntry>,
    pub alternatives: usize,
}

fn normalized_pinyin(text: &str) -> String {
    text.chars()
        .filter(|character| !character.is_whitespace())
        .flat_map(char::to_lowercase)
        .collect()
}

pub fn reconcile_vocabulary(
    observations: &[VocabularyObservation],
    entries: Vec<SentenceDictionaryEntry>,
) -> Vec<VerifiedVocabulary> {
    let mut grouped: BTreeMap<String, Vec<SentenceDictionaryEntry>> = BTreeMap::new();
    for entry in entries {
        grouped
            .entry(entry.simplified.clone())
            .or_default()
            .push(entry.clone());
        if let Some(traditional) = &entry.traditional {
            if traditional != &entry.simplified {
                grouped.entry(traditional.clone()).or_default().push(entry);
            }
        }
    }
    observations
        .iter()
        .map(|observation| {
            let mut candidates = grouped
                .get(&observation.surface_text)
                .cloned()
                .unwrap_or_default();
            let reported = observation
                .pronunciation
                .as_ref()
                .filter(|item| item.notation_code.as_str() == "pinyin")
                .map(|item| normalized_pinyin(&item.text));
            candidates.sort_by_key(|entry| {
                (
                    reported
                        .as_ref()
                        .is_none_or(|value| normalized_pinyin(&entry.pinyin) != *value),
                    entry.frequency.is_none(),
                    entry.frequency.unwrap_or(i32::MAX),
                    entry.id,
                )
            });
            let alternatives = candidates.len().saturating_sub(1);
            VerifiedVocabulary {
                observation: observation.clone(),
                dictionary: candidates.into_iter().next(),
                alternatives,
            }
        })
        .collect()
}

impl DictionaryRepository<'_> {
    pub async fn verify_sentence_vocabulary(
        &self,
        observations: &[VocabularyObservation],
    ) -> Result<Vec<VerifiedVocabulary>, DbError> {
        let distinct: BTreeSet<&str> = observations
            .iter()
            .map(|item| item.surface_text.as_str())
            .collect();
        if distinct.is_empty() {
            return Ok(reconcile_vocabulary(observations, vec![]));
        }
        let placeholders = vec!["?"; distinct.len()].join(",");
        let meaning = MeaningSelection::All.expression();
        let sql = format!(
            r#"SELECT
    id,
    simplified,
    traditional,
    pinyin,
    {meaning} AS english,
    hsk2_level,
    hsk3_level,
    frequency_rank AS frequency
FROM lexical_entry_proficiency_projection AS w
WHERE simplified IN ({placeholders})
    OR traditional IN ({placeholders})
ORDER BY id ASC"#
        );
        let values: Vec<_> = distinct.iter().map(|value| json!(value)).collect();
        let mut parameters = values.clone();
        parameters.extend(values);
        let rows: Vec<SentenceDictionaryEntry> = self.0.query(&sql, parameters).await?;
        Ok(reconcile_vocabulary(observations, rows))
    }
}
