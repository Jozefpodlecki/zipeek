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
use zipeek_browser::storage::StorageGeneration;

pub use error::ObservationFailure;
use zipeek_application::practice::observations::PracticeObservation;

fn recording_enabled(storage: &Storage) -> Result<bool, String> {
    Ok(recording_preference(storage)? == RecordingPreference::Enabled)
}

struct ObservationPort<'a> {
    storage: &'a Storage,
    generation: Option<&'a StorageGeneration>,
}

impl ObservationReconciliationPort for ObservationPort<'_> {
    type Error = PracticeSessionError;

    fn recording_enabled(&self) -> Result<bool, Self::Error> {
        if let Some(generation) = self.generation {
            generation.ensure_current()?;
        }
        recording_enabled(self.storage).map_err(PracticeSessionError::Storage)
    }

    fn record(&self, observation: &PracticeObservation) -> Result<(), Self::Error> {
        storage::record(self.storage, observation, self.generation)
            .map_err(ObservationFailure::new)?;
        Ok(())
    }
}

pub fn reconcile(
    storage: &Storage,
    session: &PracticeSession,
    generation: Option<&StorageGeneration>,
) -> Result<(), PracticeSessionError> {
    reconcile_observations(
        session,
        ObservationScope::Completed,
        &ObservationPort {
            storage,
            generation,
        },
    )
}

pub fn reconcile_progress(
    storage: &Storage,
    session: &PracticeSession,
    generation: Option<&StorageGeneration>,
) -> Result<(), PracticeSessionError> {
    reconcile_observations(
        session,
        ObservationScope::Latest,
        &ObservationPort {
            storage,
            generation,
        },
    )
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
