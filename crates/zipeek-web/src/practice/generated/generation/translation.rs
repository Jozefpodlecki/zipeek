use super::error::GenerationTrace;
use zipeek_ai_protocol::{generation_messages_for_vocabulary, parse_sentence_for_vocabulary};
use zipeek_exercises::translation::TranslationDirection;

use crate::platform::ai::AiRuntime;
use crate::platform::ai::TranslationTask;

use super::{super::GeneratedInstance, vocabulary::sentence_vocabulary};
use zipeek_core::Word;

pub(super) fn configured_translation_direction(
    selected: &str,
    ordinal: usize,
) -> Result<TranslationDirection, String> {
    match selected {
        "zh-to-en" => Ok(TranslationDirection::ChineseToEnglish),
        "en-to-zh" => Ok(TranslationDirection::EnglishToChinese),
        "mixed" if ordinal.is_multiple_of(2) => Ok(TranslationDirection::ChineseToEnglish),
        "mixed" => Ok(TranslationDirection::EnglishToChinese),
        _ => Err("Invalid saved translation direction".to_owned()),
    }
}

pub(super) async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    words: &[Word],
    seed: u64,
    selected: &str,
    ordinal: usize,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let vocabulary = sentence_vocabulary(words, seed)?;
    let direction = configured_translation_direction(selected, ordinal)?;
    trace.requesting();
    let raw = ai
        .complete_sentence_exercise(
            url,
            model,
            generation_messages_for_vocabulary(&vocabulary, direction),
            TranslationTask::SentencePair,
        )
        .await?;
    trace.received(&raw);
    let sentence = parse_sentence_for_vocabulary(&raw, &vocabulary, direction)?;
    Ok(GeneratedInstance::SentenceTranslation { sentence })
}
