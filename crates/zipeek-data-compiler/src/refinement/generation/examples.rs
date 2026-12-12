use std::collections::{BTreeMap, BTreeSet};
use std::iter;

use serde::Serialize;
use serde_json::Value;

use crate::{
    error::{CompilerError, ExampleValidationError, Result},
    lookup::{SourceIndex, numeric},
};

use super::{
    super::proposal::{Example, Proposal, invalid},
    schema::{ExampleDraft, ExamplesDraft},
};

pub const SYSTEM_PROMPT: &str = "Write natural original Mandarin dictionary examples for the intended sense. Choose ONE permitted_target_pairs item and use its simplified and traditional forms in the respective sentences. Do not mix forms from different pairs or include every variant. Provide canonical numeric Pinyin and an accurate English translation. Separate syllables, each ending in ASCII tone digit 1 through 5 (5 neutral); use v for ü. Preserve literal numeric, abbreviation or punctuation tokens only when supplied in the target reading. Do not invent pronunciations or use tone-marked vowels. For example: 我喜欢香蕉。 has pinyin wo3 xi3 huan5 xiang1 jiao1. Sense indices are zero-based. Do not quote source sentences. Return zero to three examples; omit examples when natural usage or readings are uncertain.";

#[derive(Debug, Clone, Serialize)]
pub struct TargetPair {
    simplified: String,
    traditional: String,
    pinyin: String,
}

pub fn permitted_pairs(entry: &Value) -> Result<Vec<TargetPair>> {
    let reading = entry["pinyin"]
        .as_str()
        .ok_or_else(|| invalid("example target missing reading"))?;
    iter::once(entry)
        .chain(entry["forms"].as_array().into_iter().flatten())
        .filter(|form| {
            form["pinyin"]
                .as_str()
                .is_some_and(|value| numeric(value) == numeric(reading))
        })
        .map(|form| {
            let simplified = form["simplified"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid("example target missing simplified form"))?;
            let traditional = form["traditional"]
                .as_str()
                .filter(|value| !value.trim().is_empty())
                .ok_or_else(|| invalid("example target missing traditional form"))?;
            Ok(TargetPair {
                simplified: simplified.into(),
                traditional: traditional.into(),
                pinyin: reading.into(),
            })
        })
        .collect()
}

pub fn target_matches(pairs: &[TargetPair], chinese: &str, traditional: &str) -> bool {
    pairs
        .iter()
        .any(|pair| chinese.contains(&pair.simplified) && traditional.contains(&pair.traditional))
}

fn numbered_pinyin(value: &str) -> bool {
    let mut syllables = value.split_whitespace().peekable();
    syllables.peek().is_some()
        && syllables.all(|syllable| {
            let Some((&tone, letters)) = syllable.as_bytes().split_last() else {
                return false;
            };
            !letters.is_empty()
                && matches!(tone, b'1'..=b'5')
                && letters.iter().all(u8::is_ascii_alphabetic)
        })
}

fn normalise_token(token: &str) -> Option<String> {
    let marked = "āáǎàēéěèīíǐìōóǒòūúǔùǖǘǚǜ";
    let lower = token.to_lowercase().replace("u:", "v").replace('ü', "v");
    let mut plain = String::new();
    let mut tone = None;
    for character in lower.chars() {
        if let Some(position) = marked.chars().position(|candidate| candidate == character) {
            if tone.is_some() {
                return None;
            }
            tone = Some(position % 4 + 1);
            plain.push(['a', 'e', 'i', 'o', 'u', 'v'][position / 4]);
        } else if character.is_ascii_alphabetic() {
            plain.push(character);
        } else {
            plain.clear();
            break;
        }
    }
    if let Some(tone) = tone
        && !plain.is_empty()
    {
        plain.push(char::from(b'0' + tone as u8));
        if numbered_pinyin(&plain) {
            return Some(plain);
        }
    }
    let mut syllables = Vec::new();
    let mut start = 0;
    for (position, character) in lower.char_indices() {
        if matches!(character, '1'..='5') {
            let end = position + 1;
            let syllable = &lower[start..end];
            if !numbered_pinyin(syllable) {
                return None;
            }
            syllables.push(syllable);
            start = end;
        } else if !character.is_ascii_alphabetic() {
            return None;
        }
    }
    if start == lower.len() && !syllables.is_empty() {
        Some(syllables.join(" "))
    } else {
        None
    }
}

pub fn normalise_draft_readings(pairs: &[TargetPair], draft: &mut ExamplesDraft) {
    for example in &mut draft.examples {
        let reading = example
            .pinyin
            .split_whitespace()
            .map(|token| {
                if valid_reading(token, pairs) {
                    token.to_owned()
                } else {
                    normalise_token(token).unwrap_or_else(|| token.to_owned())
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        if reading.chars().count() <= 600 && valid_reading(&reading, pairs) {
            example.pinyin = reading;
        }
    }
}

fn valid_reading(value: &str, pairs: &[TargetPair]) -> bool {
    !value.trim().is_empty()
        && value.split_whitespace().all(|token| {
            numbered_pinyin(token)
                || pairs
                    .iter()
                    .flat_map(|pair| pair.pinyin.split_whitespace())
                    .any(|literal| {
                        literal == token
                            && !literal.is_empty()
                            && literal.chars().all(|character| character.is_ascii())
                            && (!literal
                                .chars()
                                .any(|character| character.is_ascii_lowercase())
                                || literal
                                    .chars()
                                    .any(|character| character.is_ascii_punctuation()))
                            && !literal.chars().any(char::is_control)
                    })
        })
}

#[derive(Default)]
pub struct PreviousExamples {
    pub sentences: BTreeSet<String>,
    pub prefix_sha256: Option<String>,
}

#[derive(Default)]
pub struct ExampleReservations {
    owners: BTreeMap<String, BTreeSet<u32>>,
}

impl ExampleReservations {
    pub fn reserve(&mut self, owner: u32, examples: &[Example]) {
        for example in examples {
            self.owners
                .entry(example.chinese.clone())
                .or_default()
                .insert(owner);
        }
    }

    pub fn sentences(&self) -> impl Iterator<Item = &String> {
        self.owners.keys()
    }

    fn contains_other(&self, sentence: &str, owner: u32) -> bool {
        self.owners
            .get(sentence)
            .is_some_and(|owners| owners.iter().any(|candidate| *candidate != owner))
    }
}

#[derive(Clone, Copy)]
pub struct ExampleHistory<'a> {
    previous: &'a PreviousExamples,
    reservations: Option<(&'a ExampleReservations, u32)>,
}

impl PreviousExamples {
    pub fn history(&self) -> ExampleHistory<'_> {
        ExampleHistory {
            previous: self,
            reservations: None,
        }
    }

    pub fn enrichment_history<'a>(
        &'a self,
        reservations: &'a ExampleReservations,
        owner: u32,
    ) -> ExampleHistory<'a> {
        ExampleHistory {
            previous: self,
            reservations: Some((reservations, owner)),
        }
    }
}

impl ExampleHistory<'_> {
    pub fn prefix_sha256(&self) -> Option<&str> {
        self.previous.prefix_sha256.as_deref()
    }

    fn contains(&self, sentence: &str) -> bool {
        self.previous.sentences.contains(sentence)
            || self
                .reservations
                .is_some_and(|(reservations, owner)| reservations.contains_other(sentence, owner))
    }
}

struct ExampleScope<'a> {
    pairs: Vec<TargetPair>,
    senses: usize,
    used: BTreeSet<&'a str>,
    earlier: ExampleHistory<'a>,
}

impl<'a> ExampleScope<'a> {
    fn new(
        index: &'a SourceIndex,
        entry: &'a Value,
        prior: &'a [Proposal],
        previous: ExampleHistory<'a>,
    ) -> Result<Self> {
        let pairs = permitted_pairs(entry)?;
        let senses = entry["senses"]
            .as_array()
            .ok_or_else(|| invalid("example target missing senses"))?
            .len();
        let used = index
            .dictionary
            .example_sentences
            .iter()
            .map(|sentence| sentence.content.chinese.as_str())
            .chain(prior.iter().flat_map(|proposal| {
                proposal
                    .examples()
                    .iter()
                    .map(|example| example.chinese.as_str())
            }))
            .collect();
        Ok(Self {
            pairs,
            senses,
            used,
            earlier: previous,
        })
    }

    fn validate_one(
        &mut self,
        position: usize,
        sense: usize,
        chinese: &'a str,
        traditional: &str,
        pinyin: &str,
        english: &str,
    ) -> Result<()> {
        let reject = |reason| CompilerError::ExampleDraft { position, reason };
        if sense >= self.senses {
            return Err(reject(ExampleValidationError::Sense));
        }
        if !target_matches(&self.pairs, chinese, traditional) {
            return Err(reject(ExampleValidationError::TargetPair));
        }
        if [english, chinese, traditional, pinyin]
            .iter()
            .any(|value| value.trim().is_empty() || value.len() > 16_384)
        {
            return Err(reject(ExampleValidationError::Text));
        }
        if !valid_reading(pinyin, &self.pairs) {
            return Err(reject(ExampleValidationError::Pinyin));
        }
        if self.earlier.contains(chinese) || !self.used.insert(chinese) {
            return Err(reject(ExampleValidationError::Duplicate));
        }
        Ok(())
    }
}

pub fn validate_draft(
    index: &SourceIndex,
    entry: &Value,
    prior: &[Proposal],
    previous: ExampleHistory<'_>,
    draft: &ExamplesDraft,
) -> Result<()> {
    let mut scope = ExampleScope::new(index, entry, prior, previous)?;
    if draft.examples.len() > 3 {
        return Err(CompilerError::ExampleDraft {
            position: 3,
            reason: ExampleValidationError::Count,
        });
    }
    for (position, example) in draft.examples.iter().enumerate() {
        scope.validate_one(
            position,
            example.sense_index,
            &example.chinese,
            &example.traditional,
            &example.pinyin,
            &example.english,
        )?;
    }
    Ok(())
}

pub fn valid_subset<'a>(
    index: &'a SourceIndex,
    entry: &'a Value,
    prior: &'a [Proposal],
    previous: ExampleHistory<'a>,
    draft: &'a ExamplesDraft,
) -> Result<Vec<&'a ExampleDraft>> {
    let mut scope = ExampleScope::new(index, entry, prior, previous)?;
    let mut valid = Vec::new();
    for (position, example) in draft.examples.iter().take(3).enumerate() {
        if scope
            .validate_one(
                position,
                example.sense_index,
                &example.chinese,
                &example.traditional,
                &example.pinyin,
                &example.english,
            )
            .is_ok()
        {
            valid.push(example);
        }
    }
    Ok(valid)
}

pub fn validate_checkpoint(
    index: &SourceIndex,
    entry: &Value,
    prior: &[Proposal],
    previous: ExampleHistory<'_>,
    examples: &[Example],
) -> Result<()> {
    let mut scope = ExampleScope::new(index, entry, prior, previous)?;
    if examples.len() > 3 {
        return Err(CompilerError::ExampleDraft {
            position: 3,
            reason: ExampleValidationError::Count,
        });
    }
    for (position, example) in examples.iter().enumerate() {
        if example.provider.trim().is_empty()
            || example.model.trim().is_empty()
            || example.provider.len() > 256
            || example.model.len() > 256
        {
            return Err(invalid("retained example has invalid model provenance"));
        }
        scope.validate_one(
            position,
            example.sense_index,
            &example.chinese,
            &example.traditional,
            &example.pinyin,
            &example.english,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::slice;

    use super::super::super::proposal::Example;
    use super::{
        ExampleReservations, ExampleScope, PreviousExamples, TargetPair, normalise_token,
        numbered_pinyin, permitted_pairs, target_matches, valid_reading,
    };
    use serde_json::json;
    use std::collections::BTreeSet;

    #[test]
    fn only_explicit_tone_notation_is_normalised() {
        assert_eq!(normalise_token("wǒ").as_deref(), Some("wo3"));
        assert_eq!(normalise_token("nǚ").as_deref(), Some("nv3"));
        assert_eq!(normalise_token("wo3xi3").as_deref(), Some("wo3 xi3"));
        assert_eq!(normalise_token("lü4").as_deref(), Some("lv4"));
        for invalid in ["wo", "wo0", "wo6", "wǒ3", "wǒǒ", "110", "ni3,"] {
            assert_eq!(normalise_token(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn example_readings_require_separate_numbered_syllables() {
        for reading in [
            "wo3 xi3 huan5 xiang1 jiao1",
            "nv3 er2",
            "mian3",
            "Ta1 lai2 le5",
        ] {
            assert!(numbered_pinyin(reading), "{reading}");
        }
        for reading in [
            "",
            "wǒ xǐhuan xiāngjiāo",
            "wo3xi3 huan5",
            "wo xi3",
            "wo3, ni3",
            "wo0",
            "wo6",
            "3",
            "我3",
            "wo\u{30c}3",
        ] {
            assert!(!numbered_pinyin(reading), "{reading}");
        }
    }

    #[test]
    fn rejects_bad_example_before_final_batch_validation() {
        let earlier = PreviousExamples::default();
        let mut scope = ExampleScope {
            pairs: vec![TargetPair {
                simplified: "香蕉".into(),
                traditional: "香蕉".into(),
                pinyin: "xiang1 jiao1".into(),
            }],
            senses: 1,
            used: BTreeSet::new(),
            earlier: earlier.history(),
        };
        assert!(
            scope
                .validate_one(
                    0,
                    0,
                    "我喜欢香蕉。",
                    "我喜歡香蕉。",
                    "wǒ xǐhuan xiāngjiāo",
                    "I like bananas."
                )
                .is_err()
        );
        assert!(
            scope
                .validate_one(
                    0,
                    0,
                    "我喜欢香蕉。",
                    "我喜歡香蕉。",
                    "wo3 xi3 huan5 xiang1 jiao1",
                    "I like bananas."
                )
                .is_ok()
        );
        assert!(
            scope
                .validate_one(
                    1,
                    0,
                    "我喜欢香蕉。",
                    "我喜歡香蕉。",
                    "wo3 xi3 huan5 xiang1 jiao1",
                    "I like bananas."
                )
                .is_err()
        );
        assert!(
            scope
                .validate_one(
                    2,
                    1,
                    "他吃香蕉。",
                    "他吃香蕉。",
                    "ta1 chi1 xiang1 jiao1",
                    "He eats bananas."
                )
                .is_err()
        );
    }

    #[test]
    fn reserved_example_is_reusable_only_by_its_owning_entity() {
        let mut reservations = ExampleReservations::default();
        let example = Example {
            sense_index: 0,
            chinese: "犯怵".into(),
            traditional: "犯怵".into(),
            pinyin: "fan4 chu4".into(),
            english: "afraid".into(),
            provider: "fixture".into(),
            model: "fixture".into(),
        };
        reservations.reserve(10, slice::from_ref(&example));
        let previous = PreviousExamples::default();
        assert!(
            !previous
                .enrichment_history(&reservations, 10)
                .contains(&example.chinese)
        );
        assert!(
            previous
                .enrichment_history(&reservations, 11)
                .contains(&example.chinese)
        );
        reservations.reserve(11, slice::from_ref(&example));
        assert!(
            previous
                .enrichment_history(&reservations, 10)
                .contains(&example.chinese)
        );
    }

    #[test]
    fn orthographic_variants_require_one_consistent_script_pair() {
        let pairs = permitted_pairs(
            &json!({"simplified":"里面","traditional":"裏面","pinyin":"li3 mian4",
            "forms":[{"simplified":"里边","traditional":"裏邊","pinyin":"li3 mian4"}]}),
        )
        .unwrap();
        assert!(target_matches(&pairs, "他在里边。", "他在裏邊。"));
        assert!(target_matches(&pairs, "他在里面。", "他在裏面。"));
        assert!(!target_matches(&pairs, "他在里边。", "他在裏面。"));
        assert!(!target_matches(&pairs, "他在里面。", "他在裏邊。"));
    }

    #[test]
    fn numeric_and_abbreviation_readings_preserve_only_supplied_literals() {
        let pairs =
            permitted_pairs(&json!({"simplified":"110","traditional":"110","pinyin":"110"}))
                .unwrap();
        assert!(valid_reading("ta1 bo1 da3 110", &pairs));
        assert!(!valid_reading("ta1 bo1 da3 120", &pairs));
        assert!(!valid_reading("ta1 bo1 da6 110", &pairs));
        assert!(!valid_reading("tā bo1 da3 110", &pairs));
        let abbreviation =
            permitted_pairs(&json!({"simplified":"USB","traditional":"USB","pinyin":"USB"}))
                .unwrap();
        assert!(valid_reading("zhe4 shi4 USB", &abbreviation));
        assert!(!valid_reading("zhe4 shi4 HDMI", &abbreviation));
    }
}
