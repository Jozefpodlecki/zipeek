use crate::dictionary::TextReadingCandidates;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct ReadingGlyph {
    pub character: char,
    pub pinyin: Option<String>,
}

fn marked_syllable(numeric: &str) -> Option<String> {
    let (end, suffix) = numeric.char_indices().last()?;
    let base = &numeric[..end];
    let tone = suffix.to_digit(10)? as usize;
    if tone > 5 || base.is_empty() {
        return None;
    }
    let normalized = base.to_lowercase().replace("u:", "ü").replace('v', "ü");
    if tone == 0 || tone == 5 {
        return Some(normalized);
    }
    let letters: Vec<char> = normalized.chars().collect();
    let target = letters
        .iter()
        .position(|c| *c == 'a')
        .or_else(|| letters.iter().position(|c| *c == 'e'))
        .or_else(|| letters.windows(2).position(|pair| pair == &['o', 'u']))
        .or_else(|| {
            letters
                .iter()
                .rposition(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ü'))
        })?;
    let vowel = match letters[target] {
        'a' => ["ā", "á", "ǎ", "à"],
        'e' => ["ē", "é", "ě", "è"],
        'i' => ["ī", "í", "ǐ", "ì"],
        'o' => ["ō", "ó", "ǒ", "ò"],
        'u' => ["ū", "ú", "ǔ", "ù"],
        'ü' => ["ǖ", "ǘ", "ǚ", "ǜ"],
        _ => return None,
    };
    let mut result = String::new();
    for (index, character) in letters.into_iter().enumerate() {
        if index == target {
            result.push_str(vowel[tone - 1]);
        } else {
            result.push(character);
        }
    }
    Some(result)
}

pub fn aligned_syllables(text: &str, numeric: &str) -> Option<Vec<String>> {
    let syllables: Option<Vec<_>> = numeric.split_whitespace().map(marked_syllable).collect();
    let syllables = syllables?;
    (syllables.len() == text.chars().count()).then_some(syllables)
}

pub fn resolve(text: &str, candidates: &TextReadingCandidates) -> Vec<ReadingGlyph> {
    let mut word_readings: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for word in &candidates.words {
        if let Some(reading) = word.pinyin_numeric.as_deref() {
            word_readings
                .entry(&word.simplified)
                .or_default()
                .insert(reading);
        }
    }
    let mut character_readings: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for reading in &candidates.characters {
        character_readings
            .entry(&reading.character)
            .or_default()
            .insert(&reading.pinyin_numeric);
    }
    let source: Vec<char> = text.chars().collect();
    let mut result = Vec::with_capacity(source.len());
    let mut index = 0;
    while index < source.len() {
        let mut found = None;
        for size in (2..=5).rev() {
            let Some(fragment) = source.get(index..index.saturating_add(size)) else {
                continue;
            };
            let key = fragment.iter().collect::<String>();
            if let Some(readings) = word_readings.get(key.as_str()) {
                let aligned = if readings.len() == 1 {
                    readings
                        .first()
                        .and_then(|reading| aligned_syllables(&key, reading))
                } else {
                    None
                };
                found = Some((size, aligned));
                break;
            }
        }
        if let Some((count, syllables)) = found {
            for (offset, character) in source[index..index + count].iter().copied().enumerate() {
                let pinyin = syllables
                    .as_ref()
                    .and_then(|parts| parts.get(offset))
                    .cloned();
                result.push(ReadingGlyph { character, pinyin });
            }
            index += count;
        } else {
            let character = source[index];
            let key = character.to_string();
            let pinyin = character_readings
                .get(key.as_str())
                .filter(|readings| readings.len() == 1)
                .and_then(|readings| marked_syllable(readings.iter().next().unwrap()));
            result.push(ReadingGlyph { character, pinyin });
            index += 1;
        }
    }
    result
}

pub fn resolve_segment_readings(
    text: &str,
    candidates: &TextReadingCandidates,
) -> Vec<Option<String>> {
    let readings: BTreeSet<_> = candidates
        .words
        .iter()
        .filter(|word| word.simplified == text)
        .filter_map(|word| word.pinyin_numeric.as_deref())
        .collect();
    if !readings.is_empty() {
        if readings.len() == 1
            && let Some(reading) = readings.first()
            && let Some(syllables) = aligned_syllables(text, reading)
        {
            return syllables.into_iter().map(Some).collect();
        }
        return vec![None; text.chars().count()];
    }
    resolve(text, candidates)
        .into_iter()
        .map(|glyph| glyph.pinyin)
        .collect()
}

/// Resolve complete display Pinyin; an unknown or ambiguous Hanzi suppresses the hint.
pub fn complete_pinyin(text: &str, candidates: &TextReadingCandidates) -> Option<String> {
    let mut result = Vec::new();
    for glyph in resolve(text, candidates) {
        if matches!(glyph.character, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}') {
            result.push(glyph.pinyin?);
        } else if glyph.character.is_whitespace() {
            continue;
        } else if matches!(
            glyph.character,
            '。' | '，' | '！' | '？' | '、' | '；' | '：' | '.' | ',' | '!' | '?' | ';' | ':'
        ) {
            if let Some(previous) = result.last_mut() {
                previous.push(glyph.character);
            }
        } else {
            return None;
        }
    }
    (!result.is_empty()).then(|| result.join(" "))
}
