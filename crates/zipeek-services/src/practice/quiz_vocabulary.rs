use std::collections::{BTreeMap, BTreeSet};

use zipeek_core::Word;
use zipeek_exercises::{
    local_quiz::{QuizWord, gloss_index},
    practice_draft::DictionaryFilters,
};

use super::PracticeRepository;
use crate::dictionary::{DbError, DictionaryRepository, LexicalGloss};

fn quiz_word(gloss: LexicalGloss, word: &Word) -> QuizWord {
    QuizWord {
        id: word.id.as_i32(),
        hanzi: word.simplified.clone(),
        pinyin: word.pinyin.clone(),
        meaning: gloss.gloss,
        sense_id: Some(gloss.sense_id),
        parts_of_speech: gloss.parts_of_speech,
        categories: gloss.categories,
    }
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
                    .map(|row| quiz_word(row, word))
                    .filter(|candidate| !visual || candidate.visual_subject().is_some())
                    .collect::<Vec<_>>();
                let index = gloss_index(seed, word.id.as_i32(), candidates.len())?;
                Some(candidates.swap_remove(index))
            })
            .collect())
    }
}
