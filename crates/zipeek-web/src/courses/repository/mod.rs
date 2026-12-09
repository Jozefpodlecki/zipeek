use crate::platform::database::hooks::use_dictionary;
mod grammar;
mod progress;
mod world;

pub use grammar::*;
pub use world::*;

use crate::platform::database::queries::Database;

#[derive(Clone, PartialEq)]
pub struct MaterialRepository(Database);

impl MaterialRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}

#[yew::hook]
pub fn use_material_repository() -> MaterialRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("MaterialRepository requires a ready DatabaseBoundary");
    MaterialRepository::new(&database)
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct MaterialRadical {
    pub radical_number: i32,
    pub radical_glyph: String,
}
