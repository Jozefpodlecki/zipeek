use crate::statistics::LearningClock;
use crate::statistics::LearningHistoryRepository;

use zipeek_services::database::DatabaseService;

use web_sys::Storage;

use crate::settings::PreferencesStore;

use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_store::PracticeSessionStore;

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
    use zipeek_pedagogy::learning::{
        EVIDENCE_VERSION, EventId, LearningAttempt, LearningEvent, LearningEventKind,
        RecordingSource,
    };
    session.validate()?;
    if !session.is_completed() {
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
        started_at_ms: Some(session.created_at.timestamp_millis()),
        completed_at,
        source: RecordingSource::Learner,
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

pub async fn finalize_completed(
    storage: Storage,
    database: DatabaseService,
    session: PracticeSession,
    store: &PracticeSessionStore,
    notifications: &crate::shared::notifications::Notifications,
) -> Result<CompletionDisposition, String> {
    let evidence = encode_evidence(&session)
        .map_err(|error| format!("Invalid completed session: {error:?}"))?;
    let id = session.id.clone();
    let notifications = notifications.clone();
    store
        .finalize(&session, move || async move {
            let preference =
                recording_preference(&storage).map_err(PracticeSessionError::Storage)?;
            if preference == RecordingPreference::Enabled {
                LearningHistoryRepository::new(database)
                    .commit(&id, &evidence)
                    .await
                    .map_err(|error| PracticeSessionError::Storage(error.to_string()))?;
                notifications.publish();
            }
            Ok(if preference == RecordingPreference::Enabled {
                CompletionDisposition::Recorded
            } else {
                CompletionDisposition::NotRecorded
            })
        })
        .await
        .map_err(|error| error.to_string())
}
