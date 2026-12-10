use zipeek_pedagogy::learning::LearningTime;

use crate::practice::observations::ObservationScope;

use super::{PracticeSession, SessionStateError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionMutationKind {
    Save,
    Progress,
}

/// The host must hold its repository lock for the complete operation.
/// Saving must merge with authoritative progress and publish only after persistence.
pub trait SessionMutationPort {
    type Error: From<SessionStateError>;

    fn load_session(&self, id: &str) -> Result<PracticeSession, Self::Error>;
    fn save_session(&self, session: &PracticeSession) -> Result<PracticeSession, Self::Error>;
    fn recording_enabled(&self) -> Result<bool, Self::Error>;
    fn capture_time(&self, timestamp: i64) -> Result<LearningTime, Self::Error>;
    fn reconcile_session(
        &self,
        session: &PracticeSession,
        scope: ObservationScope,
    ) -> Result<(), Self::Error>;
}

pub fn mutate_session<P, F>(
    port: &P,
    id: &str,
    kind: SessionMutationKind,
    operation: F,
) -> Result<PracticeSession, P::Error>
where
    P: SessionMutationPort,
    F: FnOnce(&mut PracticeSession) -> Result<bool, P::Error>,
{
    let mut session = port.load_session(id)?;
    let previous_current = session.current;
    if operation(&mut session)? {
        if kind == SessionMutationKind::Progress
            && session.submits_incrementally()
            && session.current > previous_current
            && port.recording_enabled()?
        {
            session.capture_incremental_rounds(previous_current, |timestamp| {
                port.capture_time(timestamp)
            })?;
        }
        session = port.save_session(&session)?;
        if kind == SessionMutationKind::Progress {
            port.reconcile_session(&session, ObservationScope::Latest)?;
        }
    } else if kind == SessionMutationKind::Progress {
        port.reconcile_session(&session, ObservationScope::Completed)?;
    }
    Ok(session)
}

/// Interrupted generation may be recovered only while the host owns its
/// separate generation lock. Reconcile the durable prefix before resuming.
pub fn restore_session<P: SessionMutationPort>(
    port: &P,
    id: &str,
    recover_generation: bool,
) -> Result<PracticeSession, P::Error> {
    let mut session = port.load_session(id)?;
    port.reconcile_session(&session, ObservationScope::Completed)?;
    if session.is_completed() {
        return Ok(session);
    }
    if recover_generation && session.recover_interrupted_generation() {
        session = port.save_session(&session)?;
    }
    if session.resume_current()? {
        session = port.save_session(&session)?;
    }
    Ok(session)
}
