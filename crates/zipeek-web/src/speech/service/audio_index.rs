use std::collections::{BTreeMap, BTreeSet};
use std::mem::take;

use serde::Deserialize;
use zipeek_core::normalize_for_comparison;

pub const MAX_ARCHIVE_BYTES: usize = 256 * 1024 * 1024;
pub type Clip = [usize; 2];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioIndex {
    format: u32,
    mime: String,
    pub(super) revision: String,
    pub(super) byte_length: usize,
    words: BTreeMap<String, Clip>,
    syllables: BTreeMap<String, Clip>,
    word_readings: BTreeMap<String, BTreeSet<String>>,
}

impl AudioIndex {
    pub(super) fn counts(&self) -> (usize, usize) {
        (self.words.len(), self.syllables.len())
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.format != 1
            || self.mime != "audio/mpeg"
            || self.revision.len() != 40
            || !self.revision.bytes().all(|byte| byte.is_ascii_hexdigit())
            || self.byte_length == 0
            || self.byte_length > MAX_ARCHIVE_BYTES
            || self.words.is_empty()
            || self.syllables.is_empty()
        {
            return Err("Invalid audio archive index".into());
        }
        if self
            .word_readings
            .keys()
            .any(|word| !self.words.contains_key(word))
        {
            return Err("Audio readings reference absent words".into());
        }
        let mut ranges: Vec<_> = self
            .words
            .values()
            .chain(self.syllables.values())
            .copied()
            .collect();
        ranges.sort_unstable();
        ranges.dedup();
        let mut expected = 0;
        for [start, length] in ranges {
            if start != expected || length == 0 {
                return Err("Invalid audio archive range".into());
            }
            expected = start.checked_add(length).ok_or("Audio range overflow")?;
        }
        if expected != self.byte_length {
            return Err("Audio archive length mismatch".into());
        }
        Ok(())
    }

    pub fn clips(&self, hanzi: &str, reading: Option<&str>) -> Option<Vec<Clip>> {
        let word = self.words.get(hanzi).copied();
        let Some(reading) = reading.filter(|reading| !reading.trim().is_empty()) else {
            return word.map(|clip| vec![clip]);
        };
        let normalized = normalize_for_comparison(reading);
        let unique_word_reading = self
            .word_readings
            .get(hanzi)
            .is_some_and(|readings| readings.len() == 1 && readings.contains(&normalized));
        if hanzi.chars().count() > 1 && unique_word_reading {
            if let Some(clip) = word {
                return Some(vec![clip]);
            }
        }
        if let Some(clips) = syllable_keys(reading).and_then(|keys| {
            keys.iter()
                .map(|key| self.syllables.get(key).copied())
                .collect::<Option<Vec<_>>>()
        }) {
            return Some(clips);
        }
        if unique_word_reading {
            return word.map(|clip| vec![clip]);
        }
        None
    }
}

fn syllable_keys(reading: &str) -> Option<Vec<String>> {
    let mut keys = Vec::new();
    for part in reading
        .split(|character: char| character.is_whitespace() || matches!(character, '\'' | '’' | '-'))
        .filter(|part| !part.is_empty())
    {
        let plain = part.to_lowercase().replace("u:", "v").replace('ü', "v");
        let numeric = if plain
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || matches!(byte, b'1'..=b'5'))
        {
            plain
        } else {
            normalize_for_comparison(part)
        };
        let mut key = String::new();
        for character in numeric.chars() {
            if character.is_ascii_lowercase() {
                key.push(character);
            } else if matches!(character, '1'..='5') && !key.is_empty() {
                key.push(character);
                keys.push(take(&mut key));
            } else {
                return None;
            }
        }
        if !key.is_empty() {
            key.push('5');
            keys.push(key);
        }
    }
    (!keys.is_empty() && keys.len() <= 128).then_some(keys)
}
