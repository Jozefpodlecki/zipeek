mod assessment;
mod interaction;

pub use assessment::evaluate;
pub use interaction::{LocalQuizMode, QuizInteraction, QuizInteractionAction};

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_core::practice::ExerciseVariant;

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

/// Select a stable, independently mixed gloss index for a word and exercise seed.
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
    if !(2..=7).contains(&pair_count) || (format.is_mcq() && pair_count != 4) {
        return Err(QuizError::InvalidSelection);
    }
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
    let mut rng = zipeek_core::seeded_random::SeededRandom::new(seed);
    rng.shuffle(&mut eligible);
    let mut prompts = BTreeSet::new();
    let mut choices = BTreeSet::new();
    eligible.retain(|word| {
        let prompt = prompt_text(word, format).to_lowercase();
        let choice = option_text(word, format).to_lowercase();
        if prompts.contains(&prompt) || choices.contains(&choice) {
            return false;
        }
        prompts.insert(prompt);
        choices.insert(choice);
        true
    });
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

fn prompt_text(word: &QuizWord, format: ExerciseVariant) -> &str {
    match format {
        ExerciseVariant::MatchingEnglishPinyin
        | ExerciseVariant::MultipleChoiceMeaningHanzi
        | ExerciseVariant::MultipleChoiceMeaningPinyin => &word.meaning,
        ExerciseVariant::MatchingPinyinHanzi => &word.pinyin,
        ExerciseVariant::MatchingHanziMeaning
        | ExerciseVariant::MatchingAudioHanzi
        | ExerciseVariant::MatchingAudioMeaning
        | ExerciseVariant::MultipleChoiceHanziMeaning => &word.hanzi,
    }
}

fn option_text(word: &QuizWord, format: ExerciseVariant) -> &str {
    match format {
        ExerciseVariant::MatchingEnglishPinyin | ExerciseVariant::MultipleChoiceMeaningPinyin => {
            &word.pinyin
        }
        ExerciseVariant::MatchingPinyinHanzi
        | ExerciseVariant::MatchingAudioHanzi
        | ExerciseVariant::MultipleChoiceMeaningHanzi => &word.hanzi,
        ExerciseVariant::MatchingHanziMeaning
        | ExerciseVariant::MatchingAudioMeaning
        | ExerciseVariant::MultipleChoiceHanziMeaning => &word.meaning,
    }
}

impl QuizRound {
    pub fn prompt_for<'a>(&self, word: &'a QuizWord) -> &'a str {
        prompt_text(word, self.format)
    }

    pub fn option_for<'a>(&self, word: &'a QuizWord) -> &'a str {
        option_text(word, self.format)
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
    variants.into_iter().any(|variant| {
        matches!(
            variant,
            ExerciseVariant::MatchingAudioHanzi | ExerciseVariant::MatchingAudioMeaning
        )
    })
}
