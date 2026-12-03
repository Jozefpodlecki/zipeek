mod audit;
mod evidence;
pub(crate) use audit::RecordingAudit;
mod identity;
mod persistence;

pub(crate) use evidence::{encode_practice_event, encode_study_sets, session_id};
pub(crate) use identity::{CatalogueError, SimulatorCatalogue};
pub(crate) use persistence::{EventPersistenceError, persist_event};
pub(crate) use zipeek_simulator::{
    ActivityDistribution, AdvanceOptions, CancellationToken, EXERCISES, GAMES, Scenario,
    ScenarioBuilder, ScenarioConfiguration, SimulatedActivity,
};

