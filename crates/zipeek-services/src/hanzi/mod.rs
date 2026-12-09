mod ambient;
mod composition;
mod stroke_model;
mod strokes;

pub use composition::*;
pub use stroke_model::GlyphReference;
pub use strokes::RecognitionStrokeReference;

use crate::dictionary::Database;

#[derive(Clone, PartialEq)]
pub struct HanziRepository(Database);

impl HanziRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}


