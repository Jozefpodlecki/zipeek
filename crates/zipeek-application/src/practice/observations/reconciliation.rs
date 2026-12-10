use super::{PracticeObservation, PracticeObservationError};
use crate::practice::session::{PracticeSession, SessionStateError};

#[derive(Clone, Copy)]
pub enum ObservationScope {
    Completed,
    Latest,
}

pub trait ObservationReconciliationPort {
    type Error: From<SessionStateError> + From<PracticeObservationError>;

    fn recording_enabled(&self) -> Result<bool, Self::Error>;
    fn record(&self, observation: &PracticeObservation) -> Result<(), Self::Error>;
}

pub fn reconcile_observations<P: ObservationReconciliationPort>(
    session: &PracticeSession,
    scope: ObservationScope,
    port: &P,
) -> Result<(), P::Error> {
    if !port.recording_enabled()? {
        return Ok(());
    }
    session.validate()?;
    let start = match scope {
        ObservationScope::Completed => 0,
        ObservationScope::Latest => session.current.saturating_sub(1),
    };
    for step in session.steps.iter().take(session.current).skip(start) {
        if (matches!(scope, ObservationScope::Completed) || step.outcome.is_some())
            && (!session.submits_incrementally() || step.learning_time.is_some())
        {
            let observation = PracticeObservation::from_step(session.id.as_str(), step)?;
            port.record(&observation)?;
        }
    }
    Ok(())
}
