mod error;
mod model;

pub use error::PracticeObservationError;
pub use model::PracticeObservation;

pub const OBSERVATION_PREFIX: &str = "zipeek.practice.observation.v1.";
pub const MAX_OBSERVATION_BYTES: usize = 64 * 1024;

mod reconciliation;
pub use reconciliation::{ObservationReconciliationPort, ObservationScope, reconcile_observations};

mod journal;
pub use journal::{
    ObservationJournalError, ObservationJournalPort, ObservationRead, erase_observations,
    read_observation_inbox, record_observation,
};
