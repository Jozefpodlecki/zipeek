use zipeek_ai_protocol::saved_sentence_exercises::prepare_translation;
use zipeek_core::Word;
use zipeek_db::sentence_bank::SentenceRecord;
use zipeek_db::word_sets::MIN_PRACTICE_WORDS;
use zipeek_exercises::practice_draft::{PracticeDraft, TranslationDirection};
use zipeek_exercises::translation::TranslationDirection as ExerciseTranslationDirection;

use super::super::{SentenceSnapshot, SessionVocabulary};
use super::SessionPreparationError;

pub fn prepare_launch_sentences(
    records: Vec<SentenceRecord>,
    draft: &PracticeDraft,
) -> Result<SentenceSnapshot, SessionPreparationError> {
    let snapshot =
        SentenceSnapshot::new(records).map_err(SessionPreparationError::SentenceMaterial)?;
    if draft.has_exercise("sentence-translation") {
        let directions = match draft.translation.direction {
            TranslationDirection::ChineseToEnglish => {
                &[ExerciseTranslationDirection::ChineseToEnglish][..]
            }
            TranslationDirection::EnglishToChinese => {
                &[ExerciseTranslationDirection::EnglishToChinese][..]
            }
            TranslationDirection::Mixed => &[
                ExerciseTranslationDirection::ChineseToEnglish,
                ExerciseTranslationDirection::EnglishToChinese,
            ][..],
        };
        for direction in directions {
            let eligible = snapshot.records().iter().any(|record| {
                record.material().is_ok_and(|material| {
                    prepare_translation(material.content(), *direction).is_ok()
                })
            });
            if !eligible {
                return Err(SessionPreparationError::SentenceMaterial(
                    "No saved sentence fits the selected translation direction and word-bank limits".to_owned(),
                ));
            }
        }
    }
    Ok(snapshot)
}

pub fn prepare_acquired_vocabulary(
    words: Vec<Word>,
) -> Result<SessionVocabulary, SessionPreparationError> {
    let ids = words
        .into_iter()
        .filter(|word| !word.simplified.trim().is_empty() && !word.pinyin.trim().is_empty())
        .map(|word| word.id)
        .collect::<Vec<_>>();
    if ids.len() < MIN_PRACTICE_WORDS {
        return Err(SessionPreparationError::InsufficientAcquiredVocabulary);
    }
    Ok(SessionVocabulary::snapshot(ids)?)
}
