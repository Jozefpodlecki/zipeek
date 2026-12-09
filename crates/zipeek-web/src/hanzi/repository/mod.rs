use crate::platform::database::hooks::use_dictionary;
mod ambient;
mod composition;
mod stroke_model;
mod strokes;

pub use composition::*;
pub use stroke_model::GlyphReference;
pub use strokes::RecognitionStrokeReference;

use crate::platform::database::queries::Database;

#[derive(Clone, PartialEq)]
pub struct HanziRepository(Database);

impl HanziRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}

#[yew::hook]
pub fn use_hanzi_repository() -> HanziRepository {
    let dictionary = use_dictionary();
    let database = dictionary
        .database()
        .expect("HanziRepository requires a ready DatabaseBoundary");
    HanziRepository::new(&database)
}
