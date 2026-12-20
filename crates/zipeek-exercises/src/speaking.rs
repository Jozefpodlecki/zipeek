use zipeek_core::{Word, practice::fnv1a64};

use crate::vocabulary_round::distinct_eligible_words;

/// Stable cycle over the selected vocabulary, independent of query row order.
/// Keep the same order across endless cycles so adjacent rounds cannot repeat
/// while at least two distinct eligible written forms exist.
pub fn select_word(mut words: Vec<Word>, session_seed: u64, ordinal: usize) -> Option<Word> {
    words.retain(|word| word.simplified.chars().count() <= 128);
    words.sort_by_key(|word| word.id);
    let mut words = distinct_eligible_words(words, false);
    words.sort_by_cached_key(|word| (
        fnv1a64(&format!("speaking:{session_seed}:{}", word.id)),
        word.id,
    ));
    if words.is_empty() {
        return None;
    }
    let index = ordinal % words.len();
    Some(words.swap_remove(index))
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::WordId;

    fn word(id: i64, text: &str) -> Word {
        Word {
            id: WordId::try_from(id).unwrap(),
            simplified: text.to_owned(),
            traditional: None,
            pinyin: "reading".into(),
            pinyin_numeric: None,
            english: Some("meaning".into()),
            part_of_speech: vec![],
            hsk2_level: None,
            hsk3_level: None,
            frequency: None,
        }
    }

    #[test]
    fn selected_words_cycle_without_adjacent_duplicates() {
        let pool = vec![word(1, "界限"), word(2, "上限"), word(3, "界限")];
        let rounds = (0..6)
            .map(|ordinal| select_word(pool.clone(), 21, ordinal).unwrap().id)
            .collect::<Vec<_>>();
        assert!(rounds.windows(2).all(|pair| pair[0] != pair[1]));
        assert_eq!(&rounds[..2], &rounds[2..4]);
        let mut reordered = pool;
        reordered.reverse();
        assert_eq!(select_word(reordered, 21, 0).unwrap().id, rounds[0]);
    }

    #[test]
    fn one_word_can_repeat_and_empty_selection_is_unavailable() {
        assert!(select_word(vec![], 21, 0).is_none());
        assert_eq!(select_word(vec![word(1, "界限")], 21, 100).unwrap().id.as_i32(), 1);
    }
}
