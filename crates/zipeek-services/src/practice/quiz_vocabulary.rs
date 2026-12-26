use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::json;
use zipeek_core::Word;
use zipeek_db::dictionary::assessed_visual_candidates_sql;
use zipeek_exercises::image_questions::AssessedVisual;
use zipeek_exercises::{local_quiz::*, practice_draft::DictionaryFilters};

use super::PracticeRepository;
use crate::dictionary::*;

fn quiz_word(gloss: LexicalGloss, word: &Word) -> QuizWord {
    QuizWord {
        assessed: None,
        id: word.id.as_i32(),
        hanzi: word.simplified.clone(),
        pinyin: word.pinyin.clone(),
        meaning: gloss.gloss,
        sense_id: Some(gloss.sense_id),
        parts_of_speech: gloss.parts_of_speech,
        categories: gloss.categories,
    }
}

#[derive(Deserialize)]
struct AssessedRow {
    entry_id: u32,
    #[serde(flatten)]
    visual: AssessedVisual,
}

impl PracticeRepository {
    pub async fn quiz_vocabulary(
        &self,
        words: &[Word],
        filters: Option<&DictionaryFilters>,
        seed: u64,
        visual: bool,
    ) -> Result<Vec<QuizWord>, DbError> {
        let ids = words
            .iter()
            .map(|word| word.id.as_i32())
            .collect::<BTreeSet<_>>();
        let empty = BTreeSet::new();
        let categories = filters.map_or(&empty, |value| &value.categories);
        let parts_of_speech = filters.map_or(&empty, |value| &value.parts_of_speech);
        let rows = DictionaryRepository::new(&self.0)
            .lexical_glosses(&ids, categories, parts_of_speech)
            .await?;
        let assessments: Vec<AssessedRow> = if visual && !ids.is_empty() {
            self.0
                .query(
                    &assessed_visual_candidates_sql(),
                    vec![json!(json!(ids).to_string())],
                )
                .await?
        } else {
            Vec::new()
        };
        let mut by_sense = BTreeMap::new();
        for row in assessments {
            by_sense
                .entry((row.entry_id, row.visual.sense_id))
                .or_insert(row.visual);
        }
        let mut by_word = BTreeMap::<u32, Vec<LexicalGloss>>::new();
        for row in rows {
            by_word.entry(row.entry_id).or_default().push(row);
        }
        Ok(words
            .iter()
            .filter_map(|word| {
                let mut candidates = by_word
                    .remove(&(word.id.as_i32() as u32))?
                    .into_iter()
                    .map(|row| {
                        let key = (row.entry_id, row.sense_id);
                        let mut candidate = quiz_word(row, word);
                        candidate.assessed = by_sense.get(&key).cloned();
                        candidate
                    })
                    .filter(|candidate| !visual || candidate.visual_subject().is_some())
                    .collect::<Vec<_>>();
                if visual {
                    let mut senses = BTreeSet::new();
                    candidates.retain(|candidate| senses.insert(candidate.sense_id));
                }
                let index = gloss_index(seed, word.id.as_i32(), candidates.len())?;
                Some(candidates.swap_remove(index))
            })
            .collect())
    }
}
