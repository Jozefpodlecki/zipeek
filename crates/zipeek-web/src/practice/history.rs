use crate::shared::notifications::Notifications;
use std::collections::BTreeSet;

use serde::Deserialize;
use zipeek_db::learning::queries::LearningQuery;
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningAttempt, LearningEvent, LearningEventKind, RecordingSource,
};

use crate::statistics::{LearningClock, LearningHistoryRepository};

use zipeek_services::database::DatabaseService;

use web_sys::Storage;

use crate::settings::PreferencesStore;

use crate::practice::session_store::{PracticeSession, PracticeSessionError, PracticeSessionStore};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingPreference {
    Enabled,
    Disabled,
}

pub fn recording_preference(storage: &Storage) -> Result<RecordingPreference, String> {
    let preferences = PreferencesStore::new(storage, None).read_checked()?;
    Ok(if preferences.learning_history_enabled {
        RecordingPreference::Enabled
    } else {
        RecordingPreference::Disabled
    })
}

pub fn encode_evidence(session: &PracticeSession) -> Result<String, PracticeSessionError> {
    session.validate()?;
    if !session.is_completed() || session.submits_incrementally() {
        return Err(PracticeSessionError::NotReady);
    }
    let completed_at_ms = session
        .completed_at
        .ok_or(PracticeSessionError::InvalidResult)?
        .timestamp_millis();
    let completed_at = LearningClock::capture(completed_at_ms)
        .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
    let attempts = session
        .steps
        .iter()
        .map(|step| {
            let timestamp = step
                .finished_at
                .ok_or(PracticeSessionError::InvalidResult)?
                .timestamp_millis();
            Ok(LearningAttempt {
                id: EventId(step.id.clone()),
                exercise_id: step.exercise_id.clone(),
                occurred_at: LearningClock::capture(timestamp)
                    .map_err(|error| PracticeSessionError::Storage(error.to_string()))?,
                outcome: step
                    .outcome
                    .clone()
                    .ok_or(PracticeSessionError::InvalidResult)?,
            })
        })
        .collect::<Result<Vec<_>, PracticeSessionError>>()?;
    LearningEvent {
        version: EVIDENCE_VERSION,
        id: EventId(session.id.clone()),
        practice_session_id: None,
        started_at_ms: Some(session.created_at.timestamp_millis()),
        completed_at,
        source: RecordingSource::Learner,
        recognition_policy: session.recognition_policy,
        context: None,
        activity: LearningEventKind::Practice { attempts },
    }
    .encode()
    .map_err(|_| PracticeSessionError::InvalidResult)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionDisposition {
    Recorded,
    NotRecorded,
}

pub fn capture_incremental_rounds(
    storage: &Storage,
    session: &mut PracticeSession,
    previous_current: usize,
) -> Result<(), PracticeSessionError> {
    if recording_preference(storage).map_err(PracticeSessionError::Storage)?
        == RecordingPreference::Disabled
    {
        return Ok(());
    }
    for step in &mut session.steps[previous_current..session.current] {
        let timestamp = step
            .finished_at
            .ok_or(PracticeSessionError::InvalidResult)?;
        step.learning_time = Some(
            LearningClock::capture(timestamp.timestamp_millis())
                .map_err(|error| PracticeSessionError::Storage(error.to_string()))?,
        );
    }
    Ok(())
}

fn round_event_id(session: &PracticeSession, index: usize) -> String {
    format!("{}/round/{index}", session.id)
}

fn encode_round(session: &PracticeSession, index: usize) -> Result<String, PracticeSessionError> {
    let step = session
        .steps
        .get(index)
        .ok_or(PracticeSessionError::InvalidResult)?;
    let time = step
        .learning_time
        .clone()
        .ok_or(PracticeSessionError::InvalidResult)?;
    let id = round_event_id(session, index);
    LearningEvent {
        version: EVIDENCE_VERSION,
        id: EventId(id.clone()),
        practice_session_id: Some(EventId(session.id.clone())),
        started_at_ms: step.started_at.map(|time| time.timestamp_millis()),
        completed_at: time.clone(),
        source: RecordingSource::Learner,
        recognition_policy: session.recognition_policy,
        context: None,
        activity: LearningEventKind::Practice {
            attempts: vec![LearningAttempt {
                id: EventId(format!("{id}:0")),
                exercise_id: step.exercise_id.clone(),
                occurred_at: time,
                outcome: step
                    .outcome
                    .clone()
                    .ok_or(PracticeSessionError::InvalidResult)?,
            }],
        },
    }
    .encode()
    .map_err(|error| PracticeSessionError::Storage(error.to_string()))
}

#[derive(Deserialize)]
struct RecordedRound {
    event_id: String,
}

async fn submit_incremental(
    storage: &Storage,
    database: DatabaseService,
    session: &PracticeSession,
    notifications: &Notifications,
) -> Result<CompletionDisposition, PracticeSessionError> {
    if !session.submits_incrementally() {
        return Ok(CompletionDisposition::NotRecorded);
    }
    session.validate()?;
    let eligible = session
        .steps
        .iter()
        .take(session.current)
        .enumerate()
        .filter(|(_, step)| step.learning_time.is_some())
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return Ok(CompletionDisposition::NotRecorded);
    }
    let repository = LearningHistoryRepository::new(database);
    let existing = repository
        .query_rows::<RecordedRound>(LearningQuery::PracticeRoundEvents {
            session_id: session.id.clone(),
        })
        .await
        .map_err(|error| PracticeSessionError::Storage(error.to_string()))?
        .into_iter()
        .map(|row| row.event_id)
        .collect::<BTreeSet<_>>();
    let pending = eligible
        .into_iter()
        .filter(|(index, _)| !existing.contains(&round_event_id(session, *index)));
    for (index, _) in pending {
        if recording_preference(storage).map_err(PracticeSessionError::Storage)?
            == RecordingPreference::Disabled
        {
            return Err(PracticeSessionError::Storage("Learning history is disabled; enable it to submit previously recorded pending rounds".into()));
        }
        let id = round_event_id(session, index);
        let evidence = encode_round(session, index)?;
        repository
            .commit(&id, &evidence)
            .await
            .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
        notifications.publish();
    }
    Ok(CompletionDisposition::Recorded)
}

pub async fn flush_saved(
    storage: Storage,
    database: DatabaseService,
    id: &str,
    store: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<CompletionDisposition, PracticeSessionError> {
    let notifications = notifications.clone();
    store
        .submit_saved(id, move |session| async move {
            submit_incremental(&storage, database, &session, &notifications).await
        })
        .await
}

pub async fn discard_saved(
    storage: Storage,
    database: DatabaseService,
    session: &PracticeSession,
    store: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<(), PracticeSessionError> {
    let notifications = notifications.clone();
    store
        .discard_after(session, move |saved| async move {
            if saved.is_completed() {
                submit_completed(&storage, database, &saved, &notifications).await?;
            } else {
                submit_incremental(&storage, database, &saved, &notifications).await?;
            }
            Ok(())
        })
        .await
}

async fn submit_completed(
    storage: &Storage,
    database: DatabaseService,
    saved: &PracticeSession,
    notifications: &Notifications,
) -> Result<CompletionDisposition, PracticeSessionError> {
    if saved.submits_incrementally() {
        return submit_incremental(storage, database, saved, notifications).await;
    }
    if recording_preference(storage).map_err(PracticeSessionError::Storage)?
        == RecordingPreference::Disabled
    {
        return Ok(CompletionDisposition::NotRecorded);
    }
    let evidence = encode_evidence(saved)?;
    LearningHistoryRepository::new(database)
        .commit(&saved.id, &evidence)
        .await
        .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
    notifications.publish();
    Ok(CompletionDisposition::Recorded)
}

pub async fn finalize_completed(
    storage: Storage,
    database: DatabaseService,
    session: PracticeSession,
    store: &PracticeSessionStore,
    notifications: &Notifications,
) -> Result<CompletionDisposition, String> {
    let saved = session.clone();
    let notifications = notifications.clone();
    store
        .finalize(&session, move || async move {
            submit_completed(&storage, database, &saved, &notifications).await
        })
        .await
        .map_err(|error| error.to_string())
}
