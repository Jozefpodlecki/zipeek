pub mod analysis;
pub mod arrow;
mod history_query;
pub mod history_summary;
pub mod material_progress;
pub mod payload;
pub mod projection;
pub mod queries;
pub mod schema;
pub mod simulation;

use history_summary::HistorySummary;
use serde_json::{Value, json};
use zipeek_pedagogy::learning::assessment::{ExerciseOutcome, ExerciseVerdict};
use zipeek_pedagogy::learning::{LearningEvent, LearningEventKind, RecordingError, capability_key};

pub fn decode_event(json: &str) -> Result<LearningEvent, String> {
    LearningEvent::decode(json).map_err(|error| error.to_string())
}

pub struct RecordingStatement {
    pub sql: &'static str,
    pub parameters: Vec<Value>,
}

pub fn normalized_rows(
    id: &str,
    evidence: &str,
) -> Result<Vec<(queries::AuditEntity, Value)>, RecordingError> {
    let event = LearningEvent::decode(evidence)?;
    normalized_rows_decoded(id, evidence, &event)
}

pub fn normalized_rows_decoded(
    id: &str,
    evidence: &str,
    event: &LearningEvent,
) -> Result<Vec<(queries::AuditEntity, Value)>, RecordingError> {
    use queries::AuditEntity;
    recording_plan_decoded(id, evidence, event)?
        .into_iter()
        .map(|statement| {
            let (entity, fields): (_, &[&str]) = match statement.sql {
                schema::INSERT_EVENT => (
                    AuditEntity::Events,
                    &[
                        "event_id",
                        "kind",
                        "started_at_ms",
                        "completed_at_ms",
                        "local_day",
                        "source",
                        "context",
                        "evidence_json",
                        "summary_json",
                        "practice_session_id",
                    ],
                ),
                schema::INSERT_ATTEMPT => (
                    AuditEntity::Attempts,
                    &[
                        "attempt_id",
                        "event_id",
                        "sequence",
                        "exercise_id",
                        "occurred_at_ms",
                        "local_day",
                        "assessed",
                        "correct",
                        "assisted",
                        "result_json",
                        "time_json",
                    ],
                ),
                schema::INSERT_OBSERVATION => (
                    AuditEntity::Observations,
                    &[
                        "observation_id",
                        "attempt_id",
                        "event_id",
                        "domain",
                        "item_id",
                        "label",
                        "capability",
                        "occurred_at_ms",
                        "local_day",
                        "correct",
                        "mistakes",
                        "assisted",
                        "recognition_validated",
                        "details_json",
                    ],
                ),
                schema::INSERT_GAME => (
                    AuditEntity::Games,
                    &[
                        "event_id",
                        "game_type",
                        "rounds",
                        "correct_rounds",
                        "completed",
                        "result_json",
                    ],
                ),
                schema::INSERT_SET => (
                    AuditEntity::StudySets,
                    &[
                        "event_id",
                        "set_id",
                        "title",
                        "set_kind",
                        "item_count",
                        "items_json",
                    ],
                ),
                _ => return Err(RecordingError::InvalidIdentity),
            };
            if fields.len() != statement.parameters.len() {
                return Err(RecordingError::InvalidIdentity);
            }
            let object = fields
                .iter()
                .zip(statement.parameters)
                .map(|(field, value)| (field.to_string(), value))
                .collect::<serde_json::Map<_, _>>();
            Ok((entity, Value::Object(object)))
        })
        .collect()
}

pub fn recording_plan(id: &str, evidence: &str) -> Result<Vec<RecordingStatement>, RecordingError> {
    let event = LearningEvent::decode(evidence)?;
    recording_plan_decoded(id, evidence, &event)
}

fn recording_plan_decoded(
    id: &str,
    evidence: &str,
    event: &LearningEvent,
) -> Result<Vec<RecordingStatement>, RecordingError> {
    if event.id.0 != id {
        return Err(RecordingError::InvalidIdentity);
    }
    let kind = match &event.activity {
        LearningEventKind::Practice { .. } => "practice",
        LearningEventKind::Game(_) => "game",
        LearningEventKind::StudySet(_) => "study_set",
    };
    let mut plan = vec![RecordingStatement {
        sql: schema::INSERT_EVENT,
        parameters: vec![
            json!(id),
            json!(kind),
            json!(event.started_at_ms),
            json!(event.completed_at.utc_ms),
            json!(event.completed_at.local_date),
            json!(event.source),
            json!(event.context),
            json!(evidence),
            json!(HistorySummary::from_event(event).encode()?),
            json!(event.logical_session_id().0),
        ],
    }];
    match &event.activity {
        LearningEventKind::Practice { attempts } => {
            for (sequence, attempt) in attempts.iter().enumerate() {
                let (assessed, correct, assisted) = match &attempt.outcome {
                    ExerciseOutcome::Assessed(value) => (
                        true,
                        Some(value.verdict == ExerciseVerdict::Correct),
                        value.assisted || value.hints > 0,
                    ),
                    ExerciseOutcome::Scored { earned, possible } => {
                        (true, Some(earned == possible), false)
                    }
                    _ => (false, None, false),
                };
                plan.push(RecordingStatement {
                    sql: schema::INSERT_ATTEMPT,
                    parameters: vec![
                        json!(attempt.id.0),
                        json!(id),
                        json!(sequence),
                        json!(attempt.exercise_id),
                        json!(attempt.occurred_at.utc_ms),
                        json!(attempt.occurred_at.local_date),
                        json!(assessed),
                        json!(correct),
                        json!(assisted),
                        json!(serde_json::to_string(&attempt.outcome).map_err(|error| {
                            RecordingError::Serialization(error.to_string())
                        })?),
                        json!(
                            serde_json::to_string(&attempt.occurred_at).map_err(|error| {
                                RecordingError::Serialization(error.to_string())
                            })?
                        ),
                    ],
                });
                if let ExerciseOutcome::Assessed(assessment) = &attempt.outcome {
                    for (index, observation) in assessment.item_evidence.iter().enumerate() {
                        let Some(item) = &observation.item else {
                            continue;
                        };
                        plan.push(RecordingStatement {
                            sql: schema::INSERT_OBSERVATION,
                            parameters: vec![
                                json!(format!("{}:{index}", attempt.id.0)),
                                json!(attempt.id.0),
                                json!(id),
                                json!(item.domain()),
                                json!(item.key()),
                                json!(observation.target),
                                json!(capability_key(observation.capability)),
                                json!(attempt.occurred_at.utc_ms),
                                json!(attempt.occurred_at.local_date),
                                json!(observation.verdict == ExerciseVerdict::Correct),
                                json!(observation.mistakes),
                                json!(observation.assisted || observation.hints > 0 || assisted),
                                json!(observation.recognition_validated),
                                json!(serde_json::to_string(observation).map_err(|error| {
                                    RecordingError::Serialization(error.to_string())
                                })?),
                            ],
                        });
                    }
                }
            }
        }
        LearningEventKind::Game(result) => plan.push(RecordingStatement {
            sql: schema::INSERT_GAME,
            parameters: vec![
                json!(id),
                json!(result.game().slug()),
                json!(result.round_count()),
                json!(result.correct_rounds()),
                json!(result.summary().completed),
                json!(
                    serde_json::to_string(result)
                        .map_err(|error| RecordingError::Serialization(error.to_string()))?
                ),
            ],
        }),
        LearningEventKind::StudySet(set) => plan.push(RecordingStatement {
            sql: schema::INSERT_SET,
            parameters: vec![
                json!(id),
                json!(set.id),
                json!(set.title),
                json!(set.kind),
                json!(set.items.len()),
                json!(
                    serde_json::to_string(&set.items)
                        .map_err(|error| RecordingError::Serialization(error.to_string()))?
                ),
            ],
        }),
    }
    Ok(plan)
}
