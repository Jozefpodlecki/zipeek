use crate::platform::ai::ai_failure_message;
use zipeek_ai_protocol::saved_sentence_exercises::{
    TransformationPreparation, TransformationRequest, parse_transformation,
    transformation_json_schema, transformation_messages,
};
use zipeek_db::sentence_bank::SentenceRecord;

use crate::platform::ai::AiRuntime;
use zipeek_application::practice::GrammarSelection;

use super::super::GeneratedInstance;
use zipeek_application::practice::GenerationTrace;

const MAX_TRANSFORMATION_ATTEMPTS: usize = 4;

pub async fn transformation(
    records: &[SentenceRecord],
    ai: &AiRuntime,
    seed: u64,
    patterns: GrammarSelection,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    if records.is_empty() {
        return Err("No saved sentences".to_owned());
    }
    let pattern = patterns
        .pick(seed)
        .ok_or_else(|| "Invalid grammar selection".to_owned())?;
    let config = ai.configuration();
    let start = (seed % records.len() as u64) as usize;
    let mut reason = String::new();
    for offset in 0..records.len().min(MAX_TRANSFORMATION_ATTEMPTS) {
        let record = &records[(start + offset) % records.len()];
        let material = record.material().map_err(|error| error.to_string())?;
        if material.content().mandarin_assessment().is_none() {
            continue;
        }
        let request = TransformationRequest {
            sentence: material.content(),
            grammar_pattern_id: pattern.id,
            grammar_label: pattern.label,
            grammar_explanation: pattern.explanation,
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
                return Ok(GeneratedInstance::SentenceTransformation { content: *content });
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
