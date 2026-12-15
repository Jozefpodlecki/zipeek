use crate::platform::ai::ai_failure_message;
use zipeek_ai_protocol::contextual_sentence;
use zipeek_ai_protocol::{generation_messages_for_vocabulary, parse_sentence_for_vocabulary};
use zipeek_application::practice::{ContextualScene, GenerationTrace};
use zipeek_exercises::translation::configured_translation_direction;

use crate::dictionary::complete_pinyin;
use crate::platform::ai::AiRuntime;
use crate::platform::ai::TranslationTask;
use zipeek_services::practice::PracticeRepository;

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
    request_context: bool,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let vocabulary = sentence_vocabulary(words, seed)?;
    let direction = configured_translation_direction(selected, ordinal)?;
    trace.requesting();
    let raw = if request_context {
        ai.complete_exercise_json(
            url,
            model,
            contextual_sentence::messages(&vocabulary, direction),
            contextual_sentence::SCHEMA_NAME,
            contextual_sentence::schema(),
            512,
        )
        .await
        .map_err(|error| {
            trace.request_failed(error.class);
            ai_failure_message(error)
        })?
    } else {
        ai.complete_sentence_exercise(
            url,
            model,
            generation_messages_for_vocabulary(&vocabulary, direction),
            TranslationTask::SentencePair,
        )
        .await
        .map_err(|error| {
            trace.request_failed(error.class);
            ai_failure_message(error)
        })?
    };
    trace.received(&raw);
    let (mut sentence, contextual_scene) = if request_context {
        let (sentence, description) = contextual_sentence::parse(&raw, &vocabulary, direction)?;
        (sentence, description.and_then(ContextualScene::new))
    } else {
        (
            parse_sentence_for_vocabulary(&raw, &vocabulary, direction)?,
            None,
        )
    };
    match repository.text_reading_candidates(&sentence.chinese).await {
        Ok(candidates) => {
            sentence.pinyin = complete_pinyin(&sentence.chinese, &candidates).unwrap_or_default();
        }
        Err(error) => log::warn!("Translation pronunciation unavailable: {error}"),
    }
    Ok(GeneratedInstance::SentenceTranslation {
        sentence,
        contextual_scene,
    })
}
