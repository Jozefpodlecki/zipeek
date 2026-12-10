use super::{
    CompletionDisposition, EvidenceSubmissionPort, PracticeSession, SessionStateError,
    completed_removal_allowed, submit_completed, submit_incremental,
};

pub trait SessionFinalizationPort: EvidenceSubmissionPort {
    fn reconcile_observations(&self, session: &PracticeSession) -> Result<(), Self::Error>;
    fn discard(&self, session: &PracticeSession) -> Result<(), Self::Error>;
    fn remove_completed(&self, session: &PracticeSession) -> Result<(), Self::Error>;
}

pub async fn discard_with_history<P: SessionFinalizationPort>(
    saved: &mut PracticeSession,
    expected: &PracticeSession,
    port: &P,
) -> Result<(), P::Error> {
    if !saved.same_progress_as(expected) {
        return Err(SessionStateError::OutOfDate.into());
    }
    if saved.is_completed() {
        port.reconcile_observations(saved)?;
        submit_completed(saved, port).await?;
    } else {
        submit_incremental(saved, port).await?;
    }
    port.ensure_current()?;
    port.discard(saved)
}

pub async fn finalize_history<P: SessionFinalizationPort>(
    saved: &mut PracticeSession,
    expected: &PracticeSession,
    port: &P,
) -> Result<CompletionDisposition, P::Error> {
    completed_removal_allowed(saved, expected)?;
    port.reconcile_observations(saved)?;
    let disposition = submit_completed(saved, port).await?;
    port.ensure_current()?;
    port.remove_completed(saved)?;
    Ok(disposition)
}
