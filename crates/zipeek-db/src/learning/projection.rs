use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use zipeek_pedagogy::learning::assessment::{AssessmentEvidence, ExerciseOutcome, ExerciseVerdict};
use zipeek_pedagogy::learning::{
    LearningEvent, LearningEventKind, LearningItem, LearningTime, analysis::MAX_ITEM_EVIDENCE_ROWS,
};
use zipeek_pedagogy::{
    AssessmentFormat, DailyStatus, MistakeAllowance, RecognitionEvent, SessionEvidence,
    project_recognition,
};

#[derive(Deserialize)]
pub struct RecognitionRow {
    pub observation_id: String,
    pub event_id: String,
    pub exercise_id: String,
    pub time_json: String,
    pub details_json: String,
    pub assisted: bool,
    pub policy_json: String,
}

pub fn affected_items(event: &LearningEvent) -> BTreeSet<LearningItem> {
    let mut items = BTreeSet::new();
    if let LearningEventKind::Practice { attempts } = &event.activity {
        for attempt in attempts {
            if let ExerciseOutcome::Assessed(value) = &attempt.outcome {
                for observation in &value.item_evidence {
                    if let Some(item) = &observation.item {
                        if matches!(item, LearningItem::Hanzi(_) | LearningItem::Vocabulary(_)) {
                            items.insert(item.clone());
                        }
                    }
                }
            }
        }
    }
    items
}

impl RecognitionRow {
    pub fn into_event(self, item: &LearningItem) -> Result<RecognitionEvent<LearningItem>, String> {
        let row = self;
        let time: LearningTime =
            serde_json::from_str(&row.time_json).map_err(|error| error.to_string())?;
        let evidence: AssessmentEvidence =
            serde_json::from_str(&row.details_json).map_err(|error| error.to_string())?;
        time.validate().map_err(|error| error.to_string())?;
        if !evidence.valid() || evidence.item.as_ref() != Some(item) {
            return Err("Invalid recognition item evidence".into());
        }
        Ok(RecognitionEvent {
            attempt_id: row.observation_id,
            character: item.clone(),
            session: SessionEvidence {
                session_id: row.event_id,
                completed: true,
            },
            occurred_at_utc_ms: time.utc_ms,
            timezone_iana: time.timezone_iana,
            timezone_offset_minutes: time.offset_minutes,
            local_date: time.local_date,
            mistake_allowance: MistakeAllowance::Strict,
            policy: serde_json::from_str(&row.policy_json).map_err(|error| error.to_string())?,
            evaluator_id: row.exercise_id,
            assessment_version: "learning-evidence-4".into(),
            correct: evidence.verdict == ExerciseVerdict::Correct && evidence.mistakes == 0,
            assisted: row.assisted || evidence.assisted || evidence.hints > 0,
            format: if evidence.recognition_validated {
                AssessmentFormat::ValidatedChoice {
                    validation_id: "validated-recognition-1".into(),
                }
            } else {
                AssessmentFormat::SupportingOnly
            },
        })
    }
}

pub fn project_rows(
    item: &LearningItem,
    rows: Vec<RecognitionRow>,
    as_of_ms: i64,
) -> Result<Vec<Value>, String> {
    if rows.len() > MAX_ITEM_EVIDENCE_ROWS {
        return Err("Recognition item evidence exceeds bounded projection limit".into());
    }
    let events = rows
        .into_iter()
        .map(|row| row.into_event(item))
        .collect::<Result<Vec<_>, _>>()?;
    let as_of_ms = events
        .iter()
        .map(|event| event.occurred_at_utc_ms)
        .max()
        .unwrap_or(as_of_ms)
        .max(as_of_ms);
    let offset = events
        .last()
        .map_or(0, |event| event.timezone_offset_minutes);
    let projection = project_recognition(&events, as_of_ms)
        .map_err(|error| format!("Recognition projection failed: {error:?}"))?;
    let state = projection.states.get(item);
    let last = projection
        .days
        .iter()
        .rev()
        .find(|day| day.status == DailyStatus::Qualified)
        .map(|day| day.local_date.clone());
    Ok(vec![
        json!(item.domain()),
        json!(item.key()),
        json!(state.map_or(0, |state| state.streak_days)),
        json!(state.is_some_and(|state| state.acquired_at_utc_ms.is_some())),
        json!(state.is_some_and(|state| state.needs_review)),
        json!(last),
        json!(state.map_or(0, |state| state.current_day_correct)),
        json!(zipeek_pedagogy::learning::projection::PROJECTION_VERSION),
        json!(as_of_ms),
        json!(offset),
    ])
}
