use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use zipeek_exercises::local_quiz::QuizWord;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GeneratedMatchingResponse {
    pub words: Vec<MatchingCandidate>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatchingCandidate {
    pub hanzi: String,
    pub meaning: String,
}

pub fn validate_matching_words(words: &[QuizWord]) -> Result<(), String> {
    validate_words(words, true)
}

fn validate_words(words: &[QuizWord], require_reading: bool) -> Result<(), String> {
    if !(2..=7).contains(&words.len()) {
        return Err("Matching requires 2 to 7 distinct pairs".to_owned());
    }
    let mut hanzi = BTreeSet::new();
    let mut meaning = BTreeSet::new();
    for (index, word) in words.iter().enumerate() {
        if word.id != index as i32 + 1
            || word.hanzi.chars().count() == 0
            || word.hanzi.chars().count() > 12
            || !word
                .hanzi
                .chars()
                .all(|ch| matches!(ch as u32, 0x3400..=0x9fff | 0x20000..=0x2fa1f))
            || (require_reading && word.pinyin.trim().is_empty())
            || word.pinyin.chars().count() > 80
            || word.pinyin.chars().any(char::is_control)
            || word.meaning.trim().is_empty()
            || word.meaning.chars().count() > 160
            || word.meaning.chars().any(char::is_control)
            || !hanzi.insert(word.hanzi.clone())
            || !meaning.insert(word.meaning.trim().to_lowercase())
        {
            return Err("AI matching data has invalid, duplicate or incomplete pairs".to_owned());
        }
    }
    Ok(())
}

pub fn parse_generated_matching(raw: &str, count: usize) -> Result<Vec<QuizWord>, String> {
    if raw.len() > 16_384 {
        return Err("AI matching response is too large".to_owned());
    }
    let response: GeneratedMatchingResponse = serde_json::from_str(raw).map_err(|_| {
        "AI matching response must contain a JSON object with a words array".to_owned()
    })?;
    if response.words.len() != count {
        return Err("AI matching response contains the wrong number of pairs".to_owned());
    }
    let words = response
        .words
        .into_iter()
        .enumerate()
        .map(|(index, candidate)| QuizWord {
            id: index as i32 + 1,
            hanzi: candidate.hanzi,
            pinyin: String::new(),
            meaning: candidate.meaning,
            sense_id: None,
            parts_of_speech: Vec::new(),
            categories: Vec::new(),
        })
        .collect::<Vec<_>>();
    validate_words(&words, false)?;
    Ok(words)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn model_readings_are_rejected_and_final_readings_are_required() {
        let raw = r#"{"words":[{"hanzi":"猫","meaning":"cat"},{"hanzi":"狗","meaning":"dog"}]}"#;
        let mut words = parse_generated_matching(raw, 2).unwrap();
        assert!(validate_matching_words(&words).is_err());
        words[0].pinyin = "māo".to_owned();
        words[1].pinyin = "gǒu".to_owned();
        assert!(validate_matching_words(&words).is_ok());
        let unsolicited = raw.replace(
            "\"meaning\":\"cat\"",
            "\"meaning\":\"cat\",\"pinyin\":\"māo\"",
        );
        assert!(parse_generated_matching(&unsolicited, 2).is_err());
    }
}
