use zipeek_core::{Word, normalize_for_comparison};

use zipeek_application::practice::TypeExerciseOptions;
use zipeek_application::practice::TypePromptKind;
use zipeek_application::practice::TypedAnswerKind;
use zipeek_pedagogy::learning::assessment::AssessmentCapability;

pub fn prompt(word: &Word, kind: TypePromptKind) -> Option<&str> {
    match kind {
        TypePromptKind::Hanzi => Some(word.simplified.as_str()),
        TypePromptKind::Pinyin => Some(word.pinyin.as_str()),
        TypePromptKind::EnglishMeaning => word
            .english
            .as_deref()
            .and_then(|english| english.split(|ch| ch == '|' || ch == ';').next())
            .map(str::trim)
            .filter(|value| !value.is_empty()),
    }
}

pub fn answer(word: &Word, kind: TypedAnswerKind) -> Option<&str> {
    match kind {
        TypedAnswerKind::Pinyin => Some(word.pinyin.as_str()),
        TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => Some(word.simplified.as_str()),
        TypedAnswerKind::EnglishGloss => word
            .english
            .as_deref()
            .and_then(|english| english.split(|ch| ch == '|' || ch == ';').next())
            .map(str::trim)
            .filter(|value| !value.is_empty()),
    }
}

fn normalized_english(value: &str) -> String {
    value
        .trim()
        .trim_end_matches(|ch: char| matches!(ch, '.' | '!' | '?'))
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub fn correct(word: &Word, kind: TypedAnswerKind, submitted: &str) -> bool {
    let submitted = submitted.trim();
    if submitted.is_empty() {
        return false;
    }
    match kind {
        TypedAnswerKind::Pinyin => {
            let submitted = normalize_for_comparison(submitted);
            submitted == normalize_for_comparison(&word.pinyin)
                || word
                    .pinyin_numeric
                    .as_deref()
                    .is_some_and(|numeric| submitted == normalize_for_comparison(numeric))
        }
        TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => {
            submitted == word.simplified.trim()
                || word
                    .traditional
                    .as_deref()
                    .is_some_and(|traditional| submitted == traditional.trim())
        }
        TypedAnswerKind::EnglishGloss => word.english.as_deref().is_some_and(|english| {
            english
                .split(|ch| ch == '|' || ch == ';')
                .map(normalized_english)
                .any(|gloss| !gloss.is_empty() && gloss == normalized_english(submitted))
        }),
    }
}

pub fn capability(kind: TypedAnswerKind) -> AssessmentCapability {
    match kind {
        TypedAnswerKind::Pinyin => AssessmentCapability::PinyinReading,
        TypedAnswerKind::Hanzi => AssessmentCapability::HanziTyping,
        TypedAnswerKind::EnglishGloss => AssessmentCapability::EnglishGlossRecall,
        TypedAnswerKind::ChineseMeaning => AssessmentCapability::ChineseMeaningRecall,
    }
}

pub fn valid_word(word: &Word, options: TypeExerciseOptions) -> bool {
    options.valid()
        && prompt(word, options.prompt_kind).is_some()
        && answer(word, options.answer_kind).is_some()
}
