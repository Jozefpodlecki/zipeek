use std::collections::BTreeMap;
use zipeek_core::{Word, WordId};

use zipeek_pedagogy::learning::{LearningItem, material_selection::MaterialPriorities};

use super::{VocabularyExerciseOptions, distinct_eligible_words};

fn rank(seed: u64, id: WordId) -> u64 {
    let mut value = seed
        .wrapping_add(id.as_i32() as u64)
        .wrapping_add(0x9e3779b97f4a7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
    value ^ (value >> 31)
}

pub fn prioritize_vocabulary(
    mut words: Vec<Word>,
    options: VocabularyExerciseOptions,
    seed: u64,
    exposures: &BTreeMap<WordId, usize>,
    limit: usize,
) -> Vec<Word> {
    words.retain(|word| options.accepts(word));
    words.sort_by_key(|word| {
        (
            exposures.get(&word.id).copied().unwrap_or(0),
            rank(seed, word.id),
            word.id,
        )
    });
    let mut words = distinct_eligible_words(
        words,
        matches!(options, VocabularyExerciseOptions::WordMosaics(_)),
    );
    words.truncate(limit);
    words
}

pub fn prioritize_adaptive_vocabulary(
    words: Vec<Word>,
    options: VocabularyExerciseOptions,
    seed: u64,
    priorities: &MaterialPriorities,
    limit: usize,
) -> Vec<Word> {
    let pending = priorities.pending();
    let ordering = words
        .iter()
        .map(|word| {
            (
                word.id,
                usize::from(!pending.contains(&LearningItem::Vocabulary(word.id.as_i32()))),
            )
        })
        .collect();
    let mut words = prioritize_vocabulary(words, options, seed, &ordering, usize::MAX);
    let chosen = priorities.select(
        words
            .iter()
            .map(|word| LearningItem::Vocabulary(word.id.as_i32())),
        options.minimum_candidates(),
        seed,
    );
    let positions = chosen
        .iter()
        .enumerate()
        .map(|(index, item)| (item.clone(), index))
        .collect::<BTreeMap<_, _>>();
    words.sort_by_key(|word| {
        positions
            .get(&LearningItem::Vocabulary(word.id.as_i32()))
            .copied()
            .unwrap_or(usize::MAX)
    });
    words.truncate(limit.max(options.minimum_candidates()));
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rank_is_repeatable_and_uses_high_seed_bits() {
        let id = WordId::try_from(42_i64).unwrap();
        assert_eq!(rank(7, id), rank(7, id));
        assert_ne!(rank(7, id), rank(7 + (1_u64 << 32), id));
    }
}
