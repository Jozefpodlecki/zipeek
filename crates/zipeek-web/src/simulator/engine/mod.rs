mod audit;
mod evidence;
pub use audit::RecordingAudit;
mod identity;
mod persistence;

pub use evidence::{encode_practice_event, encode_study_sets, session_id};
pub use identity::{CatalogueError, SimulatorCatalogue};
pub use persistence::{EventPersistenceError, persist_event};
pub use zipeek_simulator::{
    ActivityDistribution, AdvanceOptions, CancellationToken, EXERCISES, GAMES, Scenario,
    ScenarioBuilder, ScenarioConfiguration, SimulatedActivity,
};

