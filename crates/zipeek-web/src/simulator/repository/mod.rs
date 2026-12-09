use crate::platform::database::hooks::use_dictionary;
mod catalogue;

pub use catalogue::*;

use crate::platform::database::queries::Database;

#[derive(Clone, PartialEq)]
pub struct SimulatorRepository(Database);

impl SimulatorRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}

#[yew::hook]
pub fn use_simulator_repository() -> SimulatorRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("SimulatorRepository requires a ready DatabaseBoundary");
    SimulatorRepository::new(&database)
}
