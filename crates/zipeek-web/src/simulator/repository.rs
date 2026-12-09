use crate::platform::database::hooks::use_dictionary;

pub use zipeek_services::simulation::*;

#[yew::hook]
pub fn use_simulator_repository() -> SimulatorRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("SimulatorRepository requires a ready DatabaseBoundary");
    SimulatorRepository::new(&database)
}
