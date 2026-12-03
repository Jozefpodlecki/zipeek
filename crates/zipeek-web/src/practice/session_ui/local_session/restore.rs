use crate::practice::session_store::PracticeSession;
use crate::practice::session_store::PracticeSessionError;
use crate::practice::session_store::PracticeSessionStore;

pub(super) fn restore_session(
    store: &PracticeSessionStore,
    id: &str,
) -> Result<PracticeSession, PracticeSessionError> {
    let mut session = store.load(id)?;
    store.reconcile_observations(&session)?;
    if session.is_completed() {
        return Ok(session);
    }
    if session.recover_interrupted_generation() {
        store.save(&session)?;
    }
    if session.start_current()? {
        session.revision = session
            .revision
            .checked_add(1)
            .ok_or(PracticeSessionError::OutOfDate)?;
        store.save(&session)?;
    }
    Ok(session)
}
