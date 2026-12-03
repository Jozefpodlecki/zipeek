use crate::statistics::learning_history::commit;

use zipeek_services::database::DatabaseService;


use web_sys::{Document, Storage};

use crate::settings::preferences::PreferencesStore;

use crate::practice::session_store::ExerciseOutcome;
use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_store::PracticeSessionStore;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RecordingPreference {
    Enabled,
    Disabled,
}

pub(crate) fn recording_preference(storage: &Storage) -> Result<RecordingPreference, String> {
    let preferences = PreferencesStore::new(storage).read_checked()?;
    Ok(if preferences.learning_history_enabled {
        RecordingPreference::Enabled
    } else {
        RecordingPreference::Disabled
    })
}

pub(crate) fn encode_evidence(session: &PracticeSession) -> Result<String, PracticeSessionError> {
    use zipeek_pedagogy::learning::{EventId,LearningAttempt,LearningEvent,LearningEventKind,RecordingSource,EVIDENCE_VERSION};
    session.validate()?;
    if !session.is_completed() { return Err(PracticeSessionError::NotReady); }
    let completed_at_ms = session.completed_at.ok_or(PracticeSessionError::InvalidResult)?.timestamp_millis();
    let completed_at = crate::statistics::learning_time::capture(completed_at_ms).map_err(PracticeSessionError::Storage)?;
    let attempts = session.steps.iter().map(|step| {
        let timestamp = step.finished_at.ok_or(PracticeSessionError::InvalidResult)?.timestamp_millis();
        Ok(LearningAttempt {
            id: EventId(step.id.clone()), exercise_id: step.exercise_id.clone(),
            occurred_at: crate::statistics::learning_time::capture(timestamp).map_err(PracticeSessionError::Storage)?,
            outcome: step.outcome.clone().ok_or(PracticeSessionError::InvalidResult)?,
        })
    }).collect::<Result<Vec<_>,PracticeSessionError>>()?;
    LearningEvent {
        version:EVIDENCE_VERSION,id:EventId(session.id.clone()),started_at_ms:Some(session.created_at.timestamp_millis()),
        completed_at,source:RecordingSource::Learner,context:None,activity:LearningEventKind::Practice { attempts },
    }.encode().map_err(|_| PracticeSessionError::InvalidResult)
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CompletionDisposition {
    Recorded,
    NotRecorded,
}

pub(crate) async fn finalize_completed(
    storage: Storage,
    document: Document,
    database: DatabaseService,
    session: PracticeSession,
    store: &PracticeSessionStore,
) -> Result<CompletionDisposition, String> {
    let evidence = encode_evidence(&session)
        .map_err(|error| format!("Invalid completed session: {error:?}"))?;
    let preference = recording_preference(&storage)?;
    if preference == RecordingPreference::Enabled {
        commit(&database, &document, &session.id, &evidence)
            .await
            .map_err(|error| format!("Learning history was not committed: {error}"))?;
    }
    store.remove_completed(&session).map_err(|error| {
        format!(
            "Learning history handling finished but temporary session cleanup failed: {error:?}"
        )
    })?;
    Ok(if preference == RecordingPreference::Enabled {
        CompletionDisposition::Recorded
    } else {
        CompletionDisposition::NotRecorded
    })
}



