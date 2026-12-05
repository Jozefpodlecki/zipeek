use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct VocabularyObservation {
    pub hanzi: String,
    pub meaning: String,
    pub pinyin: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GrammarObservation {
    pub pattern: String,
    pub explanation: String,
    pub example_fragment: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SentenceAnalysis {
    pub translation: String,
    pub alternatives: Vec<String>,
    pub features: Vec<String>,
    pub nuance: Vec<String>,
    pub difficulty: String,
    pub estimated_hsk: Option<u8>,
    pub rationale: String,
    pub vocabulary: Vec<VocabularyObservation>,
    pub grammar: Vec<GrammarObservation>,
    pub notes: Vec<String>,
}

fn meaningful(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}

fn chinese_text(value: &str) -> bool {
    value
        .chars()
        .any(|character| ('\u{3400}'..='\u{9fff}').contains(&character))
}

impl SentenceAnalysis {
    pub fn validate(&self, source: &str, direction: &str) -> Result<(), String> {
        if !matches!(direction, "zh-en" | "en-zh") || source.trim().is_empty() {
            return Err("Invalid source or translation direction".to_owned());
        }
        if !meaningful(&self.translation, 4000)
            || !meaningful(&self.rationale, 600)
            || !matches!(
                self.difficulty.as_str(),
                "beginner" | "elementary" | "intermediate" | "advanced"
            )
            || self
                .estimated_hsk
                .is_some_and(|level| !(1..=9).contains(&level))
            || self.vocabulary.len() > 24
            || self.grammar.len() > 8
            || self.notes.len() > 8
        {
            return Err("AI analysis contained invalid or oversized fields".to_owned());
        }
        if self.alternatives.len() > 3
            || self.features.len() > 8
            || self.nuance.len() > 6
            || self.alternatives.iter().any(|item| {
                !meaningful(item, 4000)
                    || item.trim() == self.translation.trim()
                    || (direction == "en-zh" && !chinese_text(item))
            })
            || self.features.iter().any(|item| !meaningful(item, 80))
            || self.nuance.iter().any(|item| !meaningful(item, 400))
        {
            return Err("AI returned invalid alternatives or sentence insights".to_owned());
        }
        if direction == "en-zh" && !chinese_text(&self.translation) {
            return Err("AI translation did not contain Chinese text".to_owned());
        }
        let chinese_sentence = if direction == "zh-en" {
            source
        } else {
            &self.translation
        };
        let mut words = BTreeSet::new();
        for word in &self.vocabulary {
            if !meaningful(&word.hanzi, 20)
                || !chinese_text(&word.hanzi)
                || !chinese_sentence.contains(word.hanzi.as_str())
                || !meaningful(&word.meaning, 200)
                || !meaningful(&word.pinyin, 120)
                || !words.insert(&word.hanzi)
            {
                return Err("AI vocabulary did not match the Chinese sentence".to_owned());
            }
        }
        for pattern in &self.grammar {
            if !meaningful(&pattern.pattern, 120)
                || !meaningful(&pattern.explanation, 500)
                || !meaningful(&pattern.example_fragment, 160)
                || !chinese_sentence.contains(pattern.example_fragment.as_str())
            {
                return Err("AI grammar evidence did not match the Chinese sentence".to_owned());
            }
        }
        if self.notes.iter().any(|note| !meaningful(note, 400)) {
            return Err("AI returned an invalid learning note".to_owned());
        }
        Ok(())
    }
}
