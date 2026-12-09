mod grammar;
mod progress;
mod world;

pub use grammar::*;
pub use world::*;

use crate::dictionary::Database;

#[derive(Clone, PartialEq)]
pub struct MaterialRepository(Database);

impl MaterialRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}



#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize)]
pub struct MaterialRadical {
    pub radical_number: i32,
    pub radical_glyph: String,
}
mod character_sets;
pub use character_sets::{CharacterSetError, CharacterSetRepository};
