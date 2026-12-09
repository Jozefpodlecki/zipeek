use super::error::GenerationTrace;
use crate::courses::MaterialRepository;
use crate::dictionary::complete_pinyin;
use crate::practice::PracticeRepository;
use crate::practice::grammar_selection::GrammarSelection;
use zipeek_ai_protocol::prompts::sentence_transformation::TransformationDraft;
use zipeek_ai_protocol::structured_schema::sentence_transformation;

use super::super::GeneratedInstance;
use crate::platform::ai::AiRuntime;

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    vocabulary: &[String],
    vocabulary_metadata: &[serde_json::Value],
    seed: u64,
    patterns: GrammarSelection,
    queries: &MaterialRepository,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let catalogue = queries
        .grammar_catalogue()
        .await
        .map_err(|error| error.to_string())?;
    let eligible = catalogue
        .iter()
        .filter(|entry| patterns.all() || patterns.contains(entry.id))
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return Err("No eligible grammar patterns".to_owned());
    }
    let entry = eligible[(seed % eligible.len() as u64) as usize];
    let expected = patterns
        .pick(seed)
        .ok_or_else(|| "Invalid grammar pattern".to_owned())?;
    if expected.id != entry.id || expected.label != entry.label {
        return Err(
            "Grammar catalogue does not match this application; regenerate the dictionary"
                .to_owned(),
        );
    }
    let mut messages = zipeek_ai_protocol::prompts::sentence_transformation::messages(
        &entry.label,
        vocabulary,
        vocabulary_metadata,
        seed,
    );
    if let Some(message) = messages.last_mut() {
        let mut payload: serde_json::Value =
            serde_json::from_str(message["content"].as_str().unwrap_or_default())
                .map_err(|error| error.to_string())?;
        payload["grammar_explanation"] = serde_json::json!(entry.explanation);
        message["content"] = serde_json::json!(payload.to_string());
    }
    trace.requesting();
    let raw = ai
        .complete_exercise_json(
            url,
            model,
            messages,
            "sentence_transformation",
            sentence_transformation(),
            2048,
        )
        .await?;
    trace.received(&raw);
    if raw.len() > 262_144 {
        return Err("AI transformation exceeds the allowed response size".to_owned());
    }
    let draft: TransformationDraft =
        serde_json::from_str(&raw).map_err(|_| "Invalid AI transformation JSON".to_owned())?;
    let content = draft.into_content();
    content.validate_target(&entry.label)?;
    if !vocabulary.iter().any(|word| {
        content.original.contains(word.as_str())
            && content.accepted_orders.iter().all(|order| {
                content
                    .with_item(|item| {
                        zipeek_exercises::sentence_transformation::answer(item, order)
                    })
                    .is_some_and(|answer| answer.contains(word.as_str()))
            })
    }) {
        return Err("Generated transformation does not retain selected vocabulary".to_owned());
    }
    Ok(GeneratedInstance::SentenceTransformation { content })
}

/// Preserve saved source readings and resolve only newly generated text.
pub async fn enrich_readings(instance: &mut GeneratedInstance, repository: &PracticeRepository) {
    let GeneratedInstance::SentenceTransformation { content } = instance else {
        return;
    };
    let text = std::iter::once(content.original.as_str())
        .chain(content.bank.iter().map(String::as_str))
        .collect::<Vec<_>>()
        .join("\n");
    let candidates = match repository.text_reading_candidates(&text).await {
        Ok(candidates) => candidates,
        Err(error) => {
            log::warn!("Transformation pronunciation unavailable: {error}");
            return;
        }
    };
    if content.original_pinyin.is_empty() {
        content.original_pinyin = complete_pinyin(&content.original, &candidates)
            .filter(|reading| reading.chars().count() <= 400)
            .unwrap_or_default();
    }
    for (tile, reading) in content.bank.iter().zip(&mut content.bank_pinyin) {
        *reading = complete_pinyin(tile, &candidates)
            .filter(|value| value.chars().count() <= 100)
            .unwrap_or_default();
    }
}
