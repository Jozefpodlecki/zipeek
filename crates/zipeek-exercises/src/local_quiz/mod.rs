use crate::image_questions;
use zipeek_core::seeded_random::SeededRandom;
use zipeek_pedagogy::learning::{
    LearningItem, assessment::AssessmentCapability, material_selection::MaterialPriorities,
};
mod assessment;
mod counts;
pub use counts::{ChoiceCounts, SelectionCounts};
mod interaction;

pub use assessment::evaluate;
pub use interaction::{LocalQuizMode, QuizInteraction, QuizInteractionAction};

use crate::image_questions::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_core::normalize_for_comparison;
use zipeek_core::practice::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizWord {
    pub id: i32,
    pub hanzi: String,
    pub meaning: String,
    pub pinyin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sense_id: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub parts_of_speech: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub categories: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assessed: Option<AssessedVisual>,
}

impl QuizWord {
    pub fn into_visual_word(self) -> VisualWord {
        VisualWord {
            id: self.id,
            hanzi: self.hanzi,
            english: self.meaning,
            assessed: self.assessed,
        }
    }
    pub fn visual_subject(&self) -> Option<String> {
        let visual = self.assessed.as_ref()?;
        (Some(visual.sense_id) == self.sense_id && visual.standalone())
            .then(|| visual.subject.clone())
    }

    pub fn visual_prompt(&self) -> Option<String> {
        self.visual_subject()
            .map(|subject| visual_prompt_for_subject(&subject))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QuizError {
    InsufficientDistinctWords,
    DuplicateIds,
    InvalidSelection,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairAttempt {
    Correct,
    Incorrect,
    AlreadyMatched,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizRound {
    pub words: Vec<QuizWord>,
    pub answer_id: i32,
    pub format: ExerciseVariant,
}

pub fn gloss_index(seed: u64, word_id: i32, count: usize) -> Option<usize> {
    if count == 0 {
        return None;
    }
    let mut random = seed.wrapping_add((word_id as u64).wrapping_mul(0x9e3779b97f4a7c15));
    random = (random ^ (random >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    random = (random ^ (random >> 27)).wrapping_mul(0x94d049bb133111eb);
    random ^= random >> 31;
    Some((random % count as u64) as usize)
}

pub fn prepare(words: &[QuizWord], seed: u64) -> Result<QuizRound, QuizError> {
    prepare_for_format(words, seed, ExerciseVariant::MatchingHanziMeaning)
}

pub fn prepare_for_format(
    words: &[QuizWord],
    seed: u64,
    format: ExerciseVariant,
) -> Result<QuizRound, QuizError> {
    prepare_for_format_with_count(words, seed, format, 4)
}

pub fn prepare_for_format_with_count(
    words: &[QuizWord],
    seed: u64,
    format: ExerciseVariant,
    pair_count: usize,
) -> Result<QuizRound, QuizError> {
    if !(2..=7).contains(&pair_count)
        || (format.is_mcq() && pair_count > usize::from(ChoiceCounts::MAX))
    {
        return Err(QuizError::InvalidSelection);
    }
    let mut eligible = compatible_candidates(words, seed, format)?;
    if eligible.len() < pair_count {
        return Err(QuizError::InsufficientDistinctWords);
    }
    eligible.truncate(pair_count);
    let answer_id = eligible[0].id;
    eligible.rotate_left(((seed >> 16) as usize) % pair_count);
    Ok(QuizRound {
        words: eligible,
        answer_id,
        format,
    })
}

pub fn assessment_capability(format: ExerciseVariant) -> Option<AssessmentCapability> {
    match format {
        ExerciseVariant::MatchingHanziMeaning
        | ExerciseVariant::MultipleChoiceHanziMeaning
        | ExerciseVariant::MultipleChoiceMeaningHanzi => {
            Some(AssessmentCapability::VocabularyMeaningMatching)
        }
        ExerciseVariant::MatchingPinyinHanzi
        | ExerciseVariant::MatchingEnglishPinyin
        | ExerciseVariant::MultipleChoiceMeaningPinyin => Some(AssessmentCapability::PinyinReading),
        _ => None,
    }
}

pub fn prepare_adaptive_for_format(
    words: &[QuizWord],
    seed: u64,
    format: ExerciseVariant,
    pair_count: usize,
    priorities: &MaterialPriorities,
) -> Result<QuizRound, QuizError> {
    if !(2..=7).contains(&pair_count)
        || (format.is_mcq() && pair_count > usize::from(ChoiceCounts::MAX))
    {
        return Err(QuizError::InvalidSelection);
    }
    let candidates = compatible_candidates_with_priorities(words, seed, format, Some(priorities))?;
    let selected = priorities.select(
        candidates
            .iter()
            .map(|word| LearningItem::Vocabulary(word.id)),
        pair_count,
        seed,
    );
    if selected.len() < pair_count {
        return Err(QuizError::InsufficientDistinctWords);
    }
    let mut words = selected
        .iter()
        .filter_map(|item| {
            candidates
                .iter()
                .find(|word| item == &LearningItem::Vocabulary(word.id))
                .cloned()
        })
        .collect::<Vec<_>>();
    let answer_id = words[0].id;
    words.rotate_left(((seed >> 16) % pair_count as u64) as usize);
    Ok(QuizRound {
        words,
        answer_id,
        format,
    })
}

pub fn compatible_candidates(
    words: &[QuizWord],
    seed: u64,
    format: ExerciseVariant,
) -> Result<Vec<QuizWord>, QuizError> {
    compatible_candidates_with_priorities(words, seed, format, None)
}

fn compatible_candidates_with_priorities(
    words: &[QuizWord],
    seed: u64,
    format: ExerciseVariant,
    priorities: Option<&MaterialPriorities>,
) -> Result<Vec<QuizWord>, QuizError> {
    let mut eligible = words
        .iter()
        .filter(|word| {
            word.id > 0
                && !word.hanzi.trim().is_empty()
                && !word.meaning.trim().is_empty()
                && !word.pinyin.trim().is_empty()
                && word.hanzi.chars().count() <= 36
                && word.meaning.chars().count() <= 160
                && word.pinyin.chars().count() <= 120
        })
        .cloned()
        .collect::<Vec<_>>();
    for word in &mut eligible {
        word.hanzi = word.hanzi.trim().to_owned();
        word.meaning = word.meaning.trim().to_owned();
        word.pinyin = word.pinyin.trim().to_owned();
    }
    eligible.sort_by_key(|word| word.id);
    if eligible.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err(QuizError::DuplicateIds);
    }
    let mut rng = SeededRandom::new(seed);
    rng.shuffle(&mut eligible);
    if let Some(priorities) = priorities {
        let pending = priorities.pending();
        eligible.sort_by_key(|word| !pending.contains(&LearningItem::Vocabulary(word.id)));
    }
    let mut prompts = BTreeSet::new();
    let mut choices = BTreeSet::new();
    let mut subjects: Vec<String> = Vec::new();
    let mut spoken = BTreeSet::new();
    let mut visual_families = BTreeSet::new();
    eligible.retain(|word| {
        let (prompt_kind, answer_kind) = format.modalities();
        let prompt = distinct_key(word, prompt_kind);
        let choice = distinct_key(word, answer_kind);
        if prompts.contains(&prompt) || choices.contains(&choice) {
            return false;
        }
        if format.needs_audio() && spoken.contains(&word.hanzi) {
            return false;
        }
        if format.needs_image() {
            let Some(visual) = &word.assessed else {
                return false;
            };
            if visual
                .family_ids
                .iter()
                .any(|id| visual_families.contains(id))
            {
                return false;
            }
            let Some(subject) = word.visual_subject() else {
                return false;
            };
            if subjects
                .iter()
                .any(|other| image_questions::confusable(other, &subject))
            {
                return false;
            }
            subjects.push(subject);
            visual_families.extend(visual.family_ids.iter().cloned());
        }
        if format.needs_audio() {
            spoken.insert(word.hanzi.clone());
        }
        prompts.insert(prompt);
        choices.insert(choice);
        true
    });
    Ok(eligible)
}

fn modality_text(word: &QuizWord, kind: QuizModality) -> &str {
    match kind {
        QuizModality::Hanzi | QuizModality::Audio => &word.hanzi,
        QuizModality::Meaning => &word.meaning,
        QuizModality::Pinyin => &word.pinyin,
        QuizModality::Image => &word.meaning,
    }
}

fn distinct_key(word: &QuizWord, kind: QuizModality) -> String {
    match kind {
        QuizModality::Audio | QuizModality::Pinyin => normalize_for_comparison(&word.pinyin),
        _ => modality_text(word, kind).to_lowercase(),
    }
}

impl QuizRound {
    pub fn image_words(&self) -> Vec<&QuizWord> {
        if !self.format.needs_image() {
            return Vec::new();
        }
        if self.format.modalities().1 == QuizModality::Image {
            self.words.iter().collect()
        } else {
            vec![self.answer()]
        }
    }

    pub fn audio_words(&self) -> Vec<&QuizWord> {
        if !self.format.needs_audio() {
            return Vec::new();
        }
        if self.format.is_mcq() && self.format.modalities().1 != QuizModality::Audio {
            vec![self.answer()]
        } else {
            self.words.iter().collect()
        }
    }

    pub fn prompt_for<'a>(&self, word: &'a QuizWord) -> &'a str {
        modality_text(word, self.format.modalities().0)
    }

    pub fn option_for<'a>(&self, word: &'a QuizWord) -> &'a str {
        modality_text(word, self.format.modalities().1)
    }

    pub fn answer(&self) -> &QuizWord {
        self.words
            .iter()
            .find(|word| word.id == self.answer_id)
            .expect("prepared round contains its answer")
    }

    pub fn grade(&self, id: i32) -> Result<bool, QuizError> {
        if !self.words.iter().any(|word| word.id == id) {
            return Err(QuizError::InvalidSelection);
        }
        Ok(id == self.answer_id)
    }

    pub fn evaluate_pair(
        &self,
        matched: &BTreeSet<i32>,
        left_id: i32,
        right_id: i32,
    ) -> Result<PairAttempt, QuizError> {
        let correct = self.pair_is_correct(left_id, right_id)?;
        if matched.contains(&left_id) || matched.contains(&right_id) {
            return Ok(PairAttempt::AlreadyMatched);
        }
        Ok(if correct {
            PairAttempt::Correct
        } else {
            PairAttempt::Incorrect
        })
    }

    pub fn pair_is_correct(&self, id: i32, expected_id: i32) -> Result<bool, QuizError> {
        if !self.words.iter().any(|word| word.id == id)
            || !self.words.iter().any(|word| word.id == expected_id)
        {
            return Err(QuizError::InvalidSelection);
        }
        Ok(id == expected_id)
    }
}

#[cfg(test)]
mod tests;

pub fn needs_waveform(variants: impl IntoIterator<Item = ExerciseVariant>) -> bool {
    variants.into_iter().any(ExerciseVariant::needs_audio)
}
