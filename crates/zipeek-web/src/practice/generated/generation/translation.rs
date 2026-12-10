use zipeek_application::practice::GenerationTrace;
use zipeek_ai_protocol::{generation_messages_for_vocabulary, parse_sentence_for_vocabulary};
use zipeek_exercises::translation::configured_translation_direction;

use crate::dictionary::complete_pinyin;
use crate::platform::ai::AiRuntime;
use crate::platform::ai::TranslationTask;
use crate::practice::PracticeRepository;

use super::super::GeneratedInstance;
use zipeek_application::practice::sentence_vocabulary;
use zipeek_core::Word;

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    repository: &PracticeRepository,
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
    let mut sentence = parse_sentence_for_vocabulary(&raw, &vocabulary, direction)?;
    match repository.text_reading_candidates(&sentence.chinese).await {
        Ok(candidates) => {
            sentence.pinyin = complete_pinyin(&sentence.chinese, &candidates).unwrap_or_default();
        }
        Err(error) => log::warn!("Translation pronunciation unavailable: {error}"),
    }
    Ok(GeneratedInstance::SentenceTranslation { sentence })
}
