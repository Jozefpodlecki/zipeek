mod evidence;
mod icon_pairs;
mod identity;
mod persistence;
mod recording;

pub use evidence::encode_study_sets;
pub use identity::{CatalogueError, SimulatorCatalogue};
pub use persistence::{EventPersistenceError, prepare_event};
pub use recording::RecordingSummary;
pub use zipeek_simulator::{
    AdvanceOptions, CancellationToken, EXERCISES, GAMES, Scenario, ScenarioBuilder,
    ScenarioConfiguration, SimulatedActivity,
};
