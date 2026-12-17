use zipeek_core::material::ValidatedSentence;
use zipeek_exercises::translation::TranslationDirection;

use crate::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedTranslationError {
    NoUsableVocabulary,
    UnsupportedMaterial,
    Serialization(String),
    IncompatibleWithExercise(String),
}

pub fn prepare_translation(
    sentence: &ValidatedSentence,
    direction: TranslationDirection,
) -> Result<Sentence, SavedTranslationError> {
    let assessment = sentence
        .assessment()
        .ok_or(SavedTranslationError::UnsupportedMaterial)?;
    let (pinyin, english) = super::mandarin_readings(sentence).ok_or(SavedTranslationError::UnsupportedMaterial)?;
    let vocabulary = SentenceVocabulary::new(
        "Saved sentence".to_owned(),
        assessment
            .analysis
            .vocabulary
            .iter()
            .filter(|word| word.form_position == 0).map(|word| word.surface_text.clone()),
    )
    .map_err(|_| SavedTranslationError::NoUsableVocabulary)?;
    let pair = SentencePair {
        chinese: sentence.draft().text().to_owned(),
        english: english.to_owned(),
    };
    let raw = serde_json::to_string(&pair)
        .map_err(|error| SavedTranslationError::Serialization(error.to_string()))?;
    let mut prepared = parse_sentence_for_vocabulary(&raw, &vocabulary, direction)
        .map_err(SavedTranslationError::IncompatibleWithExercise)?;
    prepared.pinyin = pinyin.to_owned();
    Ok(prepared)
}
