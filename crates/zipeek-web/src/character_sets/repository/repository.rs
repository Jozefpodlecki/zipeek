use std::collections::BTreeSet;

use chrono::Utc;
use web_sys::Document;
use zipeek_db::{contracts::HistoryRow, learning::queries::LearningQuery};
use zipeek_pedagogy::learning::{
    EventId, EVIDENCE_VERSION, LearningEvent, LearningEventKind, RecordingSource,
};
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, validate};
use zipeek_services::database::DatabaseService;

use crate::statistics::{commit_learning_event, query_learning_history};
use crate::statistics::capture_learning_time;

const MAX_STUDY_SETS: usize = 4000;

pub fn decode(raw: &str) -> Result<Vec<CharacterStudySet>, String> {
    let sets: Vec<CharacterStudySet> =
        serde_json::from_str(raw).map_err(|error| format!("Invalid study sets: {error}"))?;
    validate(&sets)?;
    Ok(sets)
}

fn decode_history_row(value: serde_json::Value) -> Result<LearningEvent, String> {
    let row: HistoryRow = serde_json::from_value(value).map_err(|error| error.to_string())?;
    LearningEvent::decode(&row.evidence).map_err(|error| error.to_string())
}

pub async fn read(
    database: &DatabaseService,
    document: &Document,
) -> Result<Vec<CharacterStudySet>, String> {
    let mut sets = Vec::new();
    let mut seen = BTreeSet::new();
    let mut before = None;

    loop {
        let values = query_learning_history(
            database,
            document,
            LearningQuery::Collections {
                before: before.clone(),
            },
        )
        .await?;
        if values.is_empty() {
            break;
        }

        for value in values {
            let event = decode_history_row(value)?;
            before = Some((event.completed_at.utc_ms, event.id.0));
            if let LearningEventKind::StudySet(set) = event.activity {
                if seen.insert(set.id.clone()) {
                    sets.push(set);
                }
            }
        }
        if sets.len() > MAX_STUDY_SETS {
            return Err("Too many study sets".to_owned());
        }
    }

    validate(&sets)?;
    Ok(sets)
}

pub async fn acquire(
    database: &DatabaseService,
    document: &Document,
    set: CharacterStudySet,
) -> Result<Vec<CharacterStudySet>, String> {
    validate(std::slice::from_ref(&set))?;
    let id = format!("study-set:{}", set.id);
    let existing = query_learning_history(
        database,
        document,
        LearningQuery::Event { id: id.clone() },
    )
    .await?;

    if let Some(value) = existing.into_iter().next() {
        let event = decode_history_row(value)?;
        if !matches!(event.activity, LearningEventKind::StudySet(ref saved) if saved == &set) {
            return Err("Existing study-set identity conflicts with this collection".to_owned());
        }
    } else {
        let now = Utc::now().timestamp_millis();
        let event = LearningEvent {
            version: EVIDENCE_VERSION,
            id: EventId(id),
            started_at_ms: Some(now),
            completed_at: capture_learning_time(now)?,
            source: RecordingSource::Learner,
            context: None,
            activity: LearningEventKind::StudySet(set),
        };
        let evidence = event.encode().map_err(|error| error.to_string())?;
        commit_learning_event(database, document, &event.id.0, &evidence).await?;
    }

    read(database, document).await
}
