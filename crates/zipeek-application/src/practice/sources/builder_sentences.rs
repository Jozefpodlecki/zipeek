use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use zipeek_ai_protocol::saved_sentence_exercises::prepare_translation;
use zipeek_core::material::SentenceId;
use zipeek_exercises::sentence_builder::BuilderChallenge;
use zipeek_exercises::translation::TranslationDirection;

use super::SentenceSnapshot;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PreparedBuilderSentence {
    id: SentenceId,
    challenge: BuilderChallenge,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderSentenceSnapshot {
    sentences: Vec<PreparedBuilderSentence>,
}

impl BuilderSentenceSnapshot {
    pub fn prepare(source: &SentenceSnapshot) -> Result<Option<Self>, String> {
        let mut sentences = Vec::new();
        for (ordinal, record) in source.records().iter().enumerate() {
            let material = record.material().map_err(|error| error.to_string())?;
            let content = material.content();
            let Some(assessment) = content.assessment() else {
                continue;
            };
            let Ok(sentence) = prepare_translation(content, TranslationDirection::EnglishToChinese)
            else {
                continue;
            };
            let has_lexical_segment = sentence.solution.iter().any(|tile| {
                let text = tile.trim_end_matches(|c: char| "。！？，、；：.!?,;:".contains(c));
                text.chars().count() > 1
            });
            let all_segments_attested = sentence.solution.iter().all(|tile| {
                let text = tile.trim_end_matches(|c: char| "。！？，、；：.!?,;:".contains(c));
                assessment
                    .analysis
                    .vocabulary
                    .iter()
                    .any(|word| word.form_position == 0 && word.surface_text == text)
            });
            if !has_lexical_segment && !all_segments_attested {
                continue;
            }
            let Ok(challenge) = BuilderChallenge::from_segments(
                sentence.chinese,
                sentence.english,
                sentence.pinyin,
                sentence.solution,
                assessment.explanation.text.clone(),
                ordinal as u64,
            ) else {
                continue;
            };
            sentences.push(PreparedBuilderSentence {
                id: material.id().clone(),
                challenge,
            });
        }
        if sentences.is_empty() {
            return Ok(None);
        }
        let snapshot = Self { sentences };
        snapshot.validate()?;
        Ok(Some(snapshot))
    }

    pub fn len(&self) -> usize {
        self.sentences.len()
    }

    pub fn is_empty(&self) -> bool {
        self.sentences.is_empty()
    }

    pub fn challenge(&self, session_seed: u64, ordinal: usize) -> Option<&BuilderChallenge> {
        let count = self.sentences.len();
        if count == 0 {
            return None;
        }
        let start = (session_seed % count as u64) as usize;
        self.sentences
            .get((start + ordinal % count) % count)
            .map(|item| &item.challenge)
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.is_empty() || self.len() > 1_000 {
            return Err("Choose 1–1,000 compatible saved sentences".to_owned());
        }
        let mut ids = BTreeSet::new();
        for item in &self.sentences {
            if !ids.insert(&item.id) || item.challenge.validate_prepared().is_err() {
                return Err("Invalid saved Sentence Builder material".to_owned());
            }
        }
        if serde_json::to_vec(self)
            .map_err(|error| error.to_string())?
            .len()
            > 1024 * 1024
        {
            return Err(
                "Sentence Builder snapshot is too large; choose fewer sentences".to_owned(),
            );
        }
        Ok(())
    }
}
