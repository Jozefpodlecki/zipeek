use std::collections::BTreeSet;

use chrono::Utc;
use zipeek_db::{contracts::HistoryRow, learning::queries::LearningQuery};
use zipeek_pedagogy::learning::{
    EventId, EVIDENCE_VERSION, LearningEvent, LearningEventKind, RecordingSource,
};
use zipeek_pedagogy::learning::study_sets::{CharacterStudySet, validate};
use zipeek_services::database::DatabaseService;

use crate::statistics::{LearningClock, LearningHistoryRepository};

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

pub async fn read(database: &DatabaseService) -> Result<Vec<CharacterStudySet>, String> {
    let repository = LearningHistoryRepository::new(database.clone());
    let mut sets = Vec::new();
    let mut seen = BTreeSet::new();
    let mut before = None;

    loop {
        let values = repository
            .query(LearningQuery::Collections {
                before: before.clone(),
            })
            .await
            .map_err(|error| error.to_string())?;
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
    set: CharacterStudySet,
) -> Result<Vec<CharacterStudySet>, String> {
    validate(std::slice::from_ref(&set))?;
    let id = format!("study-set:{}", set.id);
    let repository = LearningHistoryRepository::new(database.clone());
    let existing = repository
        .query(LearningQuery::Event { id: id.clone() })
        .await
        .map_err(|error| error.to_string())?;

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
            completed_at: LearningClock::capture(now).map_err(|error| error.to_string())?,
            source: RecordingSource::Learner,
            context: None,
            activity: LearningEventKind::StudySet(set),
        };
        let evidence = event.encode().map_err(|error| error.to_string())?;
        repository
            .commit(&event.id.0, &evidence)
            .await
            .map_err(|error| error.to_string())?;
    }

    read(database).await
}
