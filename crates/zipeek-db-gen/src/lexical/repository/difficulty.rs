use super::{
    batch::insert_rows,
    value::{Row, cell, row},
};
use crate::bulk::BULK_ROWS;
use crate::lexical::LexicalImportError;
use std::collections::BTreeMap;
use zipeek_core::cedict::normalize_pronunciation;
use zipeek_data_protocol::*;
use zipeek_data_protocol::difficulty::*;
use zipeek_assets::sha256_hex;
use zipeek_db::native::Connection;
pub fn insert_difficulty(
    connection: &Connection,
    data: &DifficultyDataset,
    entries: &[LexicalEntry],
) -> Result<(), LexicalImportError> {
    let framework = &data.framework;
    let id = &framework.id;
    let version = framework.version;
    insert_rows(
        connection,
        "difficulty_frameworks",
        &[row![
            id,
            version,
            &framework.reference_population,
            &framework.status,
            u32::from(framework.minimum),
            u32::from(framework.maximum),
            u32::from(framework.minimum_weight_coverage),
            &framework.aggregation,
            &framework.rounding,
            &framework.missing_policy,
            &framework.weight_unit,
            &data.calibration.status
        ]],
    )?;
    let levels = data
        .levels
        .iter()
        .map(|level| {
            Ok(row![
                id,
                version,
                u32::from(level.score),
                &level.label,
                &level.description
            ])
        })
        .collect::<Result<Vec<_>, LexicalImportError>>()?;
    insert_rows(connection, "difficulty_levels", &levels)?;
    let mut metrics = Vec::new();
    let mut rubrics = Vec::new();
    for definition in &data.definitions {
        for (order, metric) in definition.metrics.iter().enumerate() {
            metrics.push(row![
                id,
                version,
                definition.entity_type,
                &metric.id,
                order + 1,
                u32::from(metric.weight),
                metric.assessment_method,
                &metric.description
            ]);
            for rubric in &metric.rubric {
                rubrics.push(row![
                    id,
                    version,
                    definition.entity_type,
                    &metric.id,
                    u32::from(rubric.score),
                    &rubric.description
                ]);
            }
        }
    }
    insert_rows(connection, "difficulty_metrics", &metrics)?;
    insert_rows(connection, "difficulty_metric_rubrics", &rubrics)?;
    let mut calibration_examples = Vec::new();
    let mut calibration_values = Vec::new();
    for (order, example) in data.calibration.examples.iter().enumerate() {
        calibration_examples.push(row![
            id,
            version,
            order + 1,
            example.entity_type,
            &example.display,
            &example.meaning,
            &example.rationale
        ]);
        for (metric, score) in &example.scores {
            calibration_values.push(row![
                id,
                version,
                order + 1,
                example.entity_type,
                metric,
                score.map(u32::from)
            ]);
        }
    }
    insert_rows(
        connection,
        "difficulty_calibration_examples",
        &calibration_examples,
    )?;
    insert_rows(
        connection,
        "difficulty_calibration_values",
        &calibration_values,
    )?;

    let entries: BTreeMap<LexicalEntryId, &LexicalEntry> = entries.iter().map(|entry| (entry.id, entry)).collect();
    let methodology = data.vocabulary_methodology()?;
    for chunk in data.assessments.chunks(BULK_ROWS) {
        let mut assessments: Vec<Row> = Vec::new();
        let mut results: Vec<Row> = Vec::new();
        let mut values: Vec<Row> = Vec::new();
        for assessment in chunk {
            let entity = assessment.target.entity();
            let (target_key, character, entry_id, sense_id, pattern_id) = match &assessment.target {
                DifficultyTarget::Hanzi { character } => (
                    character.to_string(),
                    Some(character.to_string()),
                    None,
                    None,
                    None,
                ),
                DifficultyTarget::Vocabulary { entry_id, sense_id } => (
                    format!("{}:{}", entry_id.get(), sense_id.map_or(0, |id| id.get())),
                    None,
                    Some(entry_id.get()),
                    sense_id.map(|id| id.get()),
                    None,
                ),
                DifficultyTarget::Sentence { .. } => return Err(LexicalImportError::Source("Personal sentence difficulty cannot be imported into a dictionary".into())),
                DifficultyTarget::Grammar { pattern_id } => (
                    pattern_id.get().to_string(),
                    None,
                    None,
                    None,
                    Some(pattern_id.get()),
                ),
            };
            let score = data.assessment_score(assessment)?;
            let input_current = match (&assessment.target, assessment.input_sha256.as_deref()) {
                (DifficultyTarget::Vocabulary { entry_id, sense_id }, Some(digest)) => {
                    let entry = entries.get(entry_id).ok_or_else(|| LexicalImportError::Source("unknown difficulty entry".into()))?;
                    let context = VocabularyDifficultyContext {
                        methodology: methodology.clone(),
                        input: VocabularyDifficultyInput::from_entry(entry, *sense_id, normalize_pronunciation)?,
                    };
                    sha256_hex(&serde_json::to_vec(&context.fingerprint_input())?) == digest
                }
                _ => false,
            };
            assessments.push(row![
                id,
                version,
                entity,
                &target_key,
                character,
                entry_id,
                sense_id,
                pattern_id,
            ]);
            results.push(row![id, version, entity, &target_key,
                assessment.origin,
                assessment
                    .model_provenance
                    .as_ref()
                    .map(|model| model.provider.as_str()),
                assessment
                    .model_provenance
                    .as_ref()
                    .map(|model| model.model.as_str()),
                &assessment.proposal_sha256,
                &assessment.input_sha256,
                input_current,
                &assessment.editorial_note,
                assessment.review_status,
                u32::from(score.assessed_weight),
                score.hundredths.map(u32::from),
                score.level.map(u32::from)
            ]);
            for (metric, value) in &assessment.scores {
                values.push(row![
                    id,
                    version,
                    entity,
                    &target_key,
                    metric,
                    value.map(u32::from),
                    assessment.rationale.get(metric).map(String::as_str)
                ]);
            }
        }
        insert_rows(connection, "difficulty_assessments", &assessments)?;
        insert_rows(connection, "difficulty_assessment_results", &results)?;
        insert_rows(connection, "difficulty_assessment_values", &values)?;
    }
    Ok(())
}
