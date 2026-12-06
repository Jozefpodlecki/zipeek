use zipeek_core::material::ValidatedSentence;
use zipeek_exercises::translation::TranslationDirection;

use crate::{Sentence, SentencePair, SentenceVocabulary, parse_sentence_for_vocabulary};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SavedTranslationError {
    NoUsableVocabulary,
    Serialization(String),
    IncompatibleWithExercise(String),
}

pub fn prepare_translation(
    sentence: &ValidatedSentence,
    direction: TranslationDirection,
) -> Result<Sentence, SavedTranslationError> {
    let vocabulary = SentenceVocabulary::new(
        "Saved sentence".to_owned(),
        sentence
            .analysis()
            .vocabulary
            .iter()
            .map(|word| word.hanzi.clone()),
    )
    .map_err(|_| SavedTranslationError::NoUsableVocabulary)?;
    let pair = SentencePair {
        chinese: sentence.draft().hanzi().to_owned(),
        english: sentence.analysis().translation.clone(),
    };
    let raw = serde_json::to_string(&pair)
        .map_err(|error| SavedTranslationError::Serialization(error.to_string()))?;
    let mut prepared = parse_sentence_for_vocabulary(&raw, &vocabulary, direction)
        .map_err(SavedTranslationError::IncompatibleWithExercise)?;
    prepared.pinyin = sentence.pinyin().to_owned();
    Ok(prepared)
}
