use crate::platform::ai::ai_failure_message;
use zipeek_ai_protocol::saved_sentence_exercises::*;
use zipeek_db::sentence_bank::SentenceRecord;

use crate::platform::ai::AiRuntime;
use zipeek_application::practice::GrammarSelection;
use zipeek_exercises::sentence_transformation::GrammarTarget;

use super::super::GeneratedInstance;
use zipeek_application::practice::GenerationTrace;

const MAX_TRANSFORMATION_ATTEMPTS: usize = 4;

pub async fn transformation(
    records: &[SentenceRecord],
    ai: &AiRuntime,
    seed: u64,
    patterns: GrammarSelection,
    queries: &crate::courses::MaterialRepository,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    if records.is_empty() {
        return Err("No saved sentences".to_owned());
    }
    let catalogue = queries.grammar_catalogue().await.map_err(|error| error.to_string())?;
    let pattern = patterns.pick(&catalogue, |entry| entry.id, seed)?;
    let target = GrammarTarget {
        id: pattern.id,
        label: pattern.label.clone(),
        required_markers: queries.grammar_required_markers(pattern.id).await.map_err(|error| error.to_string())?,
    };
    let config = ai.configuration();
    let start = (seed % records.len() as u64) as usize;
    let mut reason = String::new();
    for offset in 0..records.len().min(MAX_TRANSFORMATION_ATTEMPTS) {
        let record = &records[(start + offset) % records.len()];
        let material = record.material().map_err(|error| error.to_string())?;
        if material.content().assessment().is_none() {
            continue;
        }
        let request = TransformationRequest {
            sentence: material.content(),
            grammar_pattern_id: pattern.id,
            grammar_label: &pattern.label,
            grammar_explanation: &pattern.explanation,
        };
        trace.requesting();
        let raw = ai
            .complete_exercise_json(
                &config.url,
                &config.model,
                transformation_messages(request)
                    .map_err(|error| format!("Unsupported saved sentence: {error:?}"))?,
                "saved_sentence_transformation",
                transformation_json_schema(),
                2048,
            )
            .await
            .map_err(|error| {
                trace.request_failed(error.class);
                ai_failure_message(error)
            })?;
        trace.received(&raw);
        match parse_transformation(&raw, request)
            .map_err(|error| format!("Invalid saved transformation: {error:?}"))?
        {
            TransformationPreparation::Ready(content) => {
                target.validate(&content)?;
                return Ok(GeneratedInstance::SentenceTransformation { target, content: *content });
            }
            TransformationPreparation::IncompatiblePattern { reason: detail } => {
                reason = detail;
            }
        }
    }
    Err(format!(
        "No compatible saved sentence for {} in the bounded search: {reason}",
        pattern.label
    ))
}
