use std::iter::once;

use std::collections::BTreeSet;

use zipeek_core::{Word, cedict::normalize_pronunciation, display_pinyin};

pub fn builder_bank(word: &Word, words: &[Word], seed: u64) -> Vec<char> {
    let target: Vec<char> = word.simplified.chars().collect();
    let target_characters = target.iter().copied().collect::<BTreeSet<_>>();
    let mut bank = target.clone();
    let mut distractors = BTreeSet::new();
    for candidate in words {
        for character in candidate.simplified.chars() {
            if bank.len() >= target.len() + 3 {
                break;
            }
            if !target_characters.contains(&character) && distractors.insert(character) {
                bank.push(character);
            }
        }
        if bank.len() >= target.len() + 3 {
            break;
        }
    }
    let mut state = seed ^ 0x9e37_79b9_7f4a_7c15;
    for i in (1..bank.len()).rev() {
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let position = (state.wrapping_mul(0x2545_f491_4f6c_dd1d) % (i as u64 + 1)) as usize;
        bank.swap(i, position);
    }
    bank
}

pub fn reading_for_character(character: char, preferred: &Word, vocabulary: &[Word]) -> String {
    once(preferred)
        .chain(vocabulary.iter())
        .find_map(|word| {
            let characters: Vec<char> = word.simplified.chars().collect();
            let index = characters.iter().position(|candidate| *candidate == character)?;
            if let Some(numeric) = &word.pinyin_numeric {
                let normalized = normalize_pronunciation(numeric);
                let syllables: Vec<_> = normalized.split_whitespace().collect();
                if syllables.len() == characters.len()
                    && syllables.iter().all(|syllable| {
                        syllable.ends_with(|c: char| matches!(c, '1'..='5'))
                    })
                {
                    return Some(display_pinyin(syllables[index]));
                }
            }
            let syllables: Vec<_> = word.pinyin.split_whitespace().collect();
            (characters.len() == syllables.len()).then(|| syllables[index].to_owned())
        })
        .unwrap_or_default()
}

pub fn assembled_answer(bank: &[char], selected: &[usize]) -> Option<String> {
    let mut used = BTreeSet::new();
    let mut answer = String::new();
    for index in selected {
        if !used.insert(*index) {
            return None;
        }
        answer.push(*bank.get(*index)?);
    }
    Some(answer)
}

pub fn add_tile(selected: &[usize], tile: usize, available: usize, capacity: usize) -> Vec<usize> {
    if tile >= available || selected.len() >= capacity || selected.contains(&tile) {
        return selected.to_vec();
    }
    let mut next = selected.to_vec();
    next.push(tile);
    next
}

pub fn place_tile(
    selected: &[usize],
    tile: usize,
    available: usize,
    capacity: usize,
    slot: usize,
) -> Vec<usize> {
    if tile >= available || slot >= capacity {
        return selected.to_vec();
    }
    let mut next = selected.to_vec();
    if let Some(previous) = next.iter().position(|index| *index == tile) {
        next.remove(previous);
    } else if next.len() >= capacity {
        return selected.to_vec();
    }
    next.insert(slot.min(next.len()), tile);
    next
}

pub fn remove_tile(selected: &[usize], slot: usize) -> Vec<usize> {
    let mut next = selected.to_vec();
    if slot < next.len() {
        next.remove(slot);
    }
    next
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::WordId;

    fn word(hanzi: &str, display: &str, numeric: Option<&str>) -> Word {
        Word {
            id: WordId::try_from(1_i64).unwrap(),
            simplified: hanzi.to_owned(),
            traditional: None,
            pinyin: display.to_owned(),
            pinyin_numeric: numeric.map(str::to_owned),
            english: None,
            part_of_speech: Vec::new(),
            hsk2_level: None,
            hsk3_level: None,
            frequency: None,
        }
    }

    #[test]
    fn joined_display_readings_use_numeric_syllable_boundaries() {
        let boss = word("上司", "shàngsi", Some("shang4si5"));
        let child = word("儿子", "érzi", Some("er2zi5"));
        assert_eq!(reading_for_character('上', &boss, &[]), "shàng");
        assert_eq!(reading_for_character('司', &boss, &[]), "si");
        assert_eq!(reading_for_character('儿', &boss, &[child]), "ér");
    }

    #[test]
    fn unaligned_reading_does_not_guess_a_character_mapping() {
        let preferred = word("上司", "shàngsi", Some("shang4"));
        let fallback = word("司", "sī", None);
        assert_eq!(reading_for_character('司', &preferred, &[]), "");
        assert_eq!(reading_for_character('司', &preferred, &[fallback]), "sī");
    }
}
