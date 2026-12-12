use super::{PracticeRoundId, PracticeSession, SessionStateError};
use zipeek_pedagogy::learning::{
    EVIDENCE_VERSION, EventId, LearningAttempt, LearningEvent, LearningEventKind, RecordingSource,
};

pub fn encode_evidence(session: &PracticeSession) -> Result<String, SessionStateError> {
    session.validate()?;
    if !session.is_completed() || session.submits_incrementally() {
        return Err(SessionStateError::NotReady);
    }
    let (completed_at, times) = session
        .fixed_evidence_times()
        .ok_or(SessionStateError::NotReady)?;
    let attempts = session
        .steps
        .iter()
        .zip(times)
        .map(|(step, time)| {
            Ok(LearningAttempt {
                id: EventId(step.id.clone()),
                exercise_id: step.exercise_id.clone(),
                occurred_at: time.clone(),
                outcome: step
                    .outcome
                    .clone()
                    .ok_or(SessionStateError::InvalidResult)?,
            })
        })
        .collect::<Result<Vec<_>, SessionStateError>>()?;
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
    .map_err(|_| SessionStateError::InvalidResult)
}
pub fn round_event_id(
    session: &PracticeSession,
    index: usize,
) -> Result<String, SessionStateError> {
    let step = session
        .steps
        .get(index)
        .ok_or(SessionStateError::InvalidResult)?;
    Ok(PracticeRoundId::from_step(&session.id, &step.id)?.event_id())
}

pub fn encode_round(session: &PracticeSession, index: usize) -> Result<String, SessionStateError> {
    let step = session
        .steps
        .get(index)
        .ok_or(SessionStateError::InvalidResult)?;
    let time = step
        .learning_time
        .clone()
        .ok_or(SessionStateError::InvalidResult)?;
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
                    .ok_or(SessionStateError::InvalidResult)?,
            }],
        },
    }
    .encode()
    .map_err(|error| SessionStateError::EvidenceEncoding(error.to_string()))
}
