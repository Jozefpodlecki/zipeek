mod error;
mod storage;

use crate::practice::history::recording_preference;
use zipeek_application::practice::session::RecordingPreference;
use crate::practice::session_store::{PracticeSessionError};
use zipeek_application::practice::session::{PracticeSession, PracticeStep};
use web_sys::Storage;

pub use error::ObservationFailure;
use error::ObservationStorageError;
use zipeek_application::practice::observations::PracticeObservation;

fn recording_enabled(storage: &Storage) -> Result<bool, String> {
    Ok(recording_preference(storage)? == RecordingPreference::Enabled)
}

fn record_step(
    storage: &Storage,
    session: &PracticeSession,
    step: &PracticeStep,
) -> Result<(), PracticeSessionError> {
    let observation = PracticeObservation::from_step(session.id.as_str(), step)
        .map_err(ObservationStorageError::from)
        .map_err(ObservationFailure::new)?;
    storage::record(storage, &observation).map_err(ObservationFailure::new)?;
    Ok(())
}

pub fn reconcile(storage: &Storage, session: &PracticeSession) -> Result<(), PracticeSessionError> {
    if !recording_enabled(storage).map_err(PracticeSessionError::Storage)? {
        return Ok(());
    }
    session.validate()?;
    for step in session.steps.iter().take(session.current) {
        if !session.submits_incrementally() || step.learning_time.is_some() {
            record_step(storage, session, step)?;
        }
    }
    Ok(())
}

pub fn reconcile_progress(
    storage: &Storage,
    session: &PracticeSession,
) -> Result<(), PracticeSessionError> {
    if !recording_enabled(storage).map_err(PracticeSessionError::Storage)? {
        return Ok(());
    }
    session.validate()?;
    if let Some(step) = session
        .current
        .checked_sub(1)
        .and_then(|index| session.steps.get(index))
    {
        if step.outcome.is_some()
            && (!session.submits_incrementally() || step.learning_time.is_some())
        {
            record_step(storage, session, step)?;
        }
    }
    Ok(())
}

pub fn read_inbox(storage: &Storage) -> Result<Vec<PracticeObservation>, String> {
    if !recording_enabled(storage)? {
        return Ok(Vec::new());
    }
    storage::read_inbox(storage).map_err(|error| error.to_string())
}

pub fn erase(storage: &Storage) -> Result<(), String> {
    storage::erase(storage).map_err(|error| error.to_string())
}
