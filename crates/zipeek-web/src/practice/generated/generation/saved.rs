use zipeek_ai_protocol::saved_sentence_exercises::{
    TransformationPreparation, TransformationRequest, parse_transformation, prepare_translation,
    transformation_json_schema, transformation_messages,
};
use zipeek_db::sentence_bank::SentenceRecord;

use crate::platform::ai::AiRuntime;
use zipeek_application::practice::GrammarSelection;

use super::super::GeneratedInstance;
use zipeek_application::practice::GenerationTrace;
use super::translation::configured_translation_direction;

const MAX_TRANSFORMATION_ATTEMPTS: usize = 4;

pub fn translation(
    records: &[SentenceRecord],
    seed: u64,
    selected: &str,
    ordinal: usize,
) -> Result<GeneratedInstance, String> {
    let direction = configured_translation_direction(selected, ordinal)?;
    if records.is_empty() {
        return Err("No saved sentences".to_owned());
    }
    let start = (seed % records.len() as u64) as usize;
    for offset in 0..records.len() {
        let record = &records[(start + offset) % records.len()];
        let material = record.material().map_err(|error| error.to_string())?;
        if let Ok(sentence) = prepare_translation(material.content(), direction) {
            return Ok(GeneratedInstance::SentenceTranslation { sentence });
        }
    }
    Err("No saved sentence fits this translation direction and word-bank limits".to_owned())
}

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
                transformation_messages(request),
                "saved_sentence_transformation",
                transformation_json_schema(),
                2048,
            )
            .await?;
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
