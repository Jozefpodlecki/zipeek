use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningAttempt, LearningEvent, LearningEventKind, RecordingSource,
};

use crate::statistics::LearningClock;

use web_sys::Storage;

use crate::settings::PreferencesStore;

use crate::practice::session_store::{PracticeRoundId, PracticeSession, PracticeSessionError};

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
    let (completed_at, times) = session.fixed_evidence_times().ok_or(PracticeSessionError::NotReady)?;
    let attempts = session.steps.iter().zip(times).map(|(step, time)| {
        Ok(LearningAttempt {
            id: EventId(step.id.clone()),
            exercise_id: step.exercise_id.clone(),
            occurred_at: time.clone(),
            outcome: step.outcome.clone().ok_or(PracticeSessionError::InvalidResult)?,
        })
    }).collect::<Result<Vec<_>, PracticeSessionError>>()?;
    LearningEvent {
        version: EVIDENCE_VERSION,
        id: EventId(session.id.to_string()),
        practice_session_id: None,
        started_at_ms: Some(session.created_at.timestamp_millis()),
        completed_at: completed_at.clone(),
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

pub fn round_event_id(session: &PracticeSession, index: usize) -> Result<String, PracticeSessionError> {
    let step = session.steps.get(index).ok_or(PracticeSessionError::InvalidResult)?;
    Ok(PracticeRoundId::from_step(&session.id, &step.id)?.event_id())
}

pub fn encode_round(session: &PracticeSession, index: usize) -> Result<String, PracticeSessionError> {
    let step = session
        .steps
        .get(index)
        .ok_or(PracticeSessionError::InvalidResult)?;
    let time = step
        .learning_time
        .clone()
        .ok_or(PracticeSessionError::InvalidResult)?;
    let id = round_event_id(session, index)?;
    LearningEvent {
        version: EVIDENCE_VERSION,
        id: EventId(id.clone()),
        practice_session_id: Some(EventId(session.id.to_string())),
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

