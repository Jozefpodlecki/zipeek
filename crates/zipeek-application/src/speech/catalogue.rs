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
    revision: String,
    byte_length: usize,
    words: BTreeMap<String, Clip>,
    syllables: BTreeMap<String, Clip>,
    word_readings: BTreeMap<String, BTreeSet<String>>,
}

pub const RECORDING_PAGE_SIZE: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingAsset {
    key: String,
    readings: Vec<String>,
    syllable: bool,
    clip: Clip,
    revision: String,
}

impl RecordingAsset {
    pub fn key(&self) -> &str { &self.key }
    pub fn readings(&self) -> &[String] { &self.readings }
    pub fn is_syllable(&self) -> bool { self.syllable }
    pub fn clip(&self) -> Clip { self.clip }
    pub fn offset(&self) -> usize { self.clip[0] }
    pub fn byte_length(&self) -> usize { self.clip[1] }
    pub fn revision(&self) -> &str { &self.revision }
    pub fn filename(&self) -> String { format!("recording-{}-{}.mp3", self.clip[0], self.clip[1]) }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordingPage {
    pub assets: Vec<RecordingAsset>,
    pub total: usize,
}

fn folded(value: &str) -> String {
    normalize_for_comparison(value).chars().filter(|c| !c.is_ascii_digit() && !c.is_whitespace()).collect()
}

impl AudioIndex {
    pub fn revision(&self) -> &str { &self.revision }
    pub fn byte_length(&self) -> usize { self.byte_length }
    pub fn search(&self, query: &str, page: usize) -> RecordingPage {
        let query = query.trim();
        let normalized = normalize_for_comparison(query);
        if normalized.is_empty() {
            return RecordingPage { assets: Vec::new(), total: 0 };
        }
        let plain = folded(query);
        let has_tone = normalized.bytes().any(|byte| byte.is_ascii_digit())
            || query.chars().any(|character| matches!(character, 'ā' | 'á' | 'ǎ' | 'à' | 'ē' | 'é' | 'ě' | 'è' | 'ī' | 'í' | 'ǐ' | 'ì' | 'ō' | 'ó' | 'ǒ' | 'ò' | 'ū' | 'ú' | 'ǔ' | 'ù' | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ'));
        let reading_rank = |value: &str| {
            let value = if has_tone { normalize_for_comparison(value) } else { folded(value) };
            let needle = if has_tone { &normalized } else { &plain };
            if needle.is_empty() { return None; }
            if value == *needle { Some(0) }
            else if value.starts_with(needle.as_str()) { Some(1) }
            else if value.contains(needle.as_str()) { Some(2) }
            else { None }
        };
        let word_rank = |key: &str| {
            if key == query { Some(0) }
            else if key.starts_with(query) { Some(1) }
            else if key.contains(query) { Some(2) }
            else { None }
        };
        let words = self.words.iter().filter_map(|(key, clip)| {
            let readings = self.word_readings.get(key);
            let rank = word_rank(key).into_iter().chain(
                readings.into_iter().flat_map(|values| {
                    values.iter().map(String::as_str).filter_map(&reading_rank)
                })
            ).min()?;
            Some((rank, false, key, clip, readings))
        });
        let syllables = self.syllables.iter().filter_map(|(key, clip)| {
            Some((reading_rank(key)?, true, key, clip, None))
        });
        let mut matches = words.chain(syllables).collect::<Vec<_>>();
        matches.sort_unstable_by(|a, b| (a.0, a.1, a.2).cmp(&(b.0, b.1, b.2)));
        let total = matches.len();
        let assets = matches.into_iter()
            .skip(page.saturating_mul(RECORDING_PAGE_SIZE))
            .take(RECORDING_PAGE_SIZE)
            .map(|(_, syllable, key, clip, readings)| RecordingAsset {
                key: key.clone(),
                readings: readings.map(|values| values.iter().cloned().collect()).unwrap_or_default(),
                syllable,
                clip: *clip,
                revision: self.revision.clone(),
            })
            .collect();
        RecordingPage { assets, total }
    }

    pub fn contains_asset(&self, asset: &RecordingAsset) -> bool {
        let entries = if asset.syllable { &self.syllables } else { &self.words };
        self.revision == asset.revision && entries.get(&asset.key) == Some(&asset.clip)
    }

    pub fn counts(&self) -> (usize, usize) {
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
