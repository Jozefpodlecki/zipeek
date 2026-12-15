mod ambient;
mod availability;
mod composition;
mod stroke_model;
mod strokes;

pub use availability::HanziAvailability;
pub use composition::*;
pub use stroke_model::GlyphReference;
pub use strokes::{StrokeRecognitionError, StrokeStudyError};

use crate::dictionary::Database;

#[derive(Clone, PartialEq)]
pub struct HanziRepository(Database);

impl HanziRepository {
    pub fn new(database: &Database) -> Self {
        Self(database.clone())
    }
}
