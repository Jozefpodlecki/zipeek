use crate::courses::MaterialRepository;
use crate::dictionary::complete_pinyin;
use crate::platform::ai::ai_failure_message;
use zipeek_services::practice::PracticeRepository;
use std::iter::once;
use zipeek_ai_protocol::prompts::sentence_transformation::{
    TransformationDraft, messages as transformation_messages,
};
use zipeek_ai_protocol::structured_schema::sentence_transformation;
use zipeek_application::practice::GenerationTrace;
use zipeek_application::practice::GrammarSelection;
use zipeek_exercises::sentence_transformation::{GrammarTarget, answer as transformation_answer};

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
    trace.describe_preparation(&format!("Vocabulary: {}", vocabulary.join(", ")));
    let catalogue = queries
        .grammar_catalogue()
        .await
        .map_err(|error| error.to_string())?;
    let entry = patterns.pick(&catalogue, |entry| entry.id, seed)?;
    let target = GrammarTarget {
        id: entry.id,
        label: entry.label.clone(),
        required_markers: queries.grammar_required_markers(entry.id).await.map_err(|error| error.to_string())?,
    };
    trace.describe_preparation(&format!(
        "Grammar: {}\nVocabulary: {}",
        entry.label,
        vocabulary.join(", "),
    ));
    let mut messages = transformation_messages(&entry.label, vocabulary, vocabulary_metadata, seed);
    if let Some(message) = messages.last_mut() {
        let mut payload: serde_json::Value =
            serde_json::from_str(message["content"].as_str().unwrap_or_default())
                .map_err(|error| error.to_string())?;
        payload["grammar_explanation"] = serde_json::json!(entry.explanation);
        payload["grammar_template"] = serde_json::json!(entry.template);
        payload["grammar_functions"] = serde_json::json!(entry.function_labels);
        payload["grammar_example"] = serde_json::json!(entry.example);
        payload["required_markers"] = serde_json::json!(target.required_markers);
        message["content"] = serde_json::json!(payload.to_string());
    }
    log::debug!(
        "Practice request schema=sentence_transformation output_budget=2048 prompt_bytes={}",
        messages
            .iter()
            .filter_map(|message| message["content"].as_str())
            .map(str::len)
            .sum::<usize>()
    );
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
        .await
        .map_err(|error| {
            trace.request_failed(error.class);
            ai_failure_message(error)
        })?;
    trace.received(&raw);
    if raw.len() > 262_144 {
        return Err("AI transformation exceeds the allowed response size".to_owned());
    }
    let draft: TransformationDraft =
        serde_json::from_str(&raw).map_err(|_| "Invalid AI transformation JSON".to_owned())?;
    let content = draft.into_content();
    target.validate(&content)?;
    if !vocabulary.iter().any(|word| {
        content.original.contains(word.as_str())
            && content.accepted_orders.iter().all(|order| {
                content
                    .with_item(|item| transformation_answer(item, order))
                    .is_some_and(|answer| answer.contains(word.as_str()))
            })
    }) {
        return Err("Generated transformation does not retain selected vocabulary".to_owned());
    }
    Ok(GeneratedInstance::SentenceTransformation { target, content })
}

pub async fn enrich_readings(instance: &mut GeneratedInstance, repository: &PracticeRepository) {
    let GeneratedInstance::SentenceTransformation { content, .. } = instance else {
        return;
    };
    let text = once(content.original.as_str())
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
