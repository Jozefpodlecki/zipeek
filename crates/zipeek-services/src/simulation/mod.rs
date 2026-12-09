mod catalogue;

pub use catalogue::*;

use crate::dictionary::Database;

#[derive(Clone, PartialEq)]
pub struct SimulatorRepository(Database);

impl SimulatorRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}



mod loader;
pub use loader::CatalogueLoadError;
