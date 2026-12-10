use zipeek_application::practice::observations::{
    ObservationReconciliationPort, ObservationScope, reconcile_observations,
};
mod error;
mod storage;

use crate::practice::history::recording_preference;
use crate::practice::session_store::PracticeSessionError;
use web_sys::Storage;
use zipeek_application::practice::session::PracticeSession;
use zipeek_application::practice::session::RecordingPreference;

pub use error::ObservationFailure;
use zipeek_application::practice::observations::PracticeObservation;

fn recording_enabled(storage: &Storage) -> Result<bool, String> {
    Ok(recording_preference(storage)? == RecordingPreference::Enabled)
}

struct ObservationPort<'a>(&'a Storage);

impl ObservationReconciliationPort for ObservationPort<'_> {
    type Error = PracticeSessionError;

    fn recording_enabled(&self) -> Result<bool, Self::Error> {
        recording_enabled(self.0).map_err(PracticeSessionError::Storage)
    }

    fn record(&self, observation: &PracticeObservation) -> Result<(), Self::Error> {
        storage::record(self.0, observation).map_err(ObservationFailure::new)?;
        Ok(())
    }
}

pub fn reconcile(storage: &Storage, session: &PracticeSession) -> Result<(), PracticeSessionError> {
    reconcile_observations(
        session,
        ObservationScope::Completed,
        &ObservationPort(storage),
    )
}

pub fn reconcile_progress(
    storage: &Storage,
    session: &PracticeSession,
) -> Result<(), PracticeSessionError> {
    reconcile_observations(session, ObservationScope::Latest, &ObservationPort(storage))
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
