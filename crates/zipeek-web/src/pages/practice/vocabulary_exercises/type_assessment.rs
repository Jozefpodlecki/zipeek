use zipeek_core::{Word, normalize_for_comparison};

use crate::models::{TypeExerciseOptions, TypePromptKind, TypedAnswerKind};
use crate::services::practice_session_store::AssessmentCapability;

pub(super) fn prompt(word: &Word, kind: TypePromptKind) -> Option<&str> {
    match kind {
        TypePromptKind::Hanzi => Some(word.simplified.as_str()),
        TypePromptKind::Pinyin => Some(word.pinyin.as_str()),
        TypePromptKind::EnglishMeaning => word.english.as_deref()
            .and_then(|english| english.split(|ch| ch == '|' || ch == ';').next())
            .map(str::trim).filter(|value| !value.is_empty()),
    }
}

pub(super) fn answer(word: &Word, kind: TypedAnswerKind) -> Option<&str> {
    match kind {
        TypedAnswerKind::Pinyin => Some(word.pinyin.as_str()),
        TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => Some(word.simplified.as_str()),
        TypedAnswerKind::EnglishGloss => word.english.as_deref()
            .and_then(|english| english.split(|ch| ch == '|' || ch == ';').next())
            .map(str::trim).filter(|value| !value.is_empty()),
    }
}

fn normalized_english(value: &str) -> String {
    value.trim().trim_end_matches(|ch: char| matches!(ch, '.' | '!' | '?')).split_whitespace()
        .collect::<Vec<_>>().join(" ").to_lowercase()
}

pub(super) fn correct(word: &Word, kind: TypedAnswerKind, submitted: &str) -> bool {
    let submitted = submitted.trim();
    if submitted.is_empty() {
        return false;
    }
    match kind {
        TypedAnswerKind::Pinyin => {
            let submitted = normalize_for_comparison(submitted);
            submitted == normalize_for_comparison(&word.pinyin)
                || word.pinyin_numeric.as_deref()
                    .is_some_and(|numeric| submitted == normalize_for_comparison(numeric))
        }
        TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => {
            submitted == word.simplified.trim()
                || word.traditional.as_deref().is_some_and(|traditional| submitted == traditional.trim())
        }
        TypedAnswerKind::EnglishGloss => {
            word.english.as_deref().is_some_and(|english| {
                english.split(|ch| ch == '|' || ch == ';').map(normalized_english)
                    .any(|gloss| !gloss.is_empty() && gloss == normalized_english(submitted))
            })
        }
    }
}

pub(super) fn capability(kind: TypedAnswerKind) -> AssessmentCapability {
    match kind {
        TypedAnswerKind::Pinyin => AssessmentCapability::PinyinReading,
        TypedAnswerKind::Hanzi => AssessmentCapability::HanziTyping,
        TypedAnswerKind::EnglishGloss => AssessmentCapability::EnglishGlossRecall,
        TypedAnswerKind::ChineseMeaning => AssessmentCapability::ChineseMeaningRecall,
    }
}

pub(super) fn valid_word(word: &Word, options: TypeExerciseOptions) -> bool {
    options.valid() && prompt(word, options.prompt_kind).is_some()
        && answer(word, options.answer_kind).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::WordId;

    fn word() -> Word {
        Word {
            id: WordId::try_from(1).unwrap(), simplified: "谢谢".into(),
            traditional: Some("謝謝".into()), pinyin: "xiè xie".into(),
            pinyin_numeric: Some("xie4 xie5".into()),
            english: Some("thank you|thanks".into()), part_of_speech: vec![],
            hsk2_level: None, hsk3_level: None, frequency: None,
        }
    }

    #[test]
    fn assessment_uses_the_configured_representation() {
        let word = word();
        assert!(correct(&word, TypedAnswerKind::Pinyin, "xie4 xie5"));
        assert!(correct(&word, TypedAnswerKind::Hanzi, "謝謝"));
        assert!(correct(&word, TypedAnswerKind::EnglishGloss, "THANKS!"));
        assert!(correct(&word, TypedAnswerKind::ChineseMeaning, "谢谢"));
        assert!(!correct(&word, TypedAnswerKind::Hanzi, "xiè xie"));
        assert!(!correct(&word, TypedAnswerKind::EnglishGloss, "谢谢"));
    }

    #[test]
    fn rejects_missing_answers_and_unsupported_pairs() {
        let mut word = word();
        word.english = None;
        assert!(!valid_word(&word, TypeExerciseOptions {
            prompt_kind: TypePromptKind::EnglishMeaning, answer_kind: TypedAnswerKind::Hanzi,
            ..TypeExerciseOptions::default()
        }));
        assert!(!TypeExerciseOptions {
            prompt_kind: TypePromptKind::Hanzi, answer_kind: TypedAnswerKind::Hanzi,
            ..TypeExerciseOptions::default()
        }.valid());
    }
}
