use serde::Deserialize;
use zipeek_hanzi_writing::reference_medians;

use crate::platform::database::queries::DbError;

#[derive(Clone, PartialEq, Deserialize)]
pub struct GlyphReference {
    pub strokes: Vec<String>,
    pub medians: Vec<Vec<[f64; 2]>>,
}

#[derive(Deserialize)]
pub struct StrokeRow {
    stroke_count: usize,
    strokes_json: String,
    medians_json: String,
}

impl StrokeRow {
    pub fn decode(self) -> Result<GlyphReference, DbError> {
        let strokes: Vec<String> = serde_json::from_str(&self.strokes_json)
            .map_err(|error| DbError::Decode(format!("Invalid stroke paths: {error}")))?;
        let medians: Vec<Vec<[f64; 2]>> = serde_json::from_str(&self.medians_json)
            .map_err(|error| DbError::Decode(format!("Invalid stroke medians: {error}")))?;
        if self.stroke_count == 0
            || self.stroke_count > 100
            || self.stroke_count != strokes.len()
            || strokes.iter().any(|path| {
                path.trim().is_empty()
                    || path.len() > 100_000
                    || !path.bytes().all(|byte| {
                        byte.is_ascii_digit()
                            || byte.is_ascii_whitespace()
                            || b".,+-MmLlHhVvCcSsQqTtAaZzEe".contains(&byte)
                    })
            })
            || medians
                .iter()
                .any(|median| median.len() < 2 || median.len() > 10_000)
        {
            return Err(DbError::Decode(
                "Invalid stroke-reference count, path or median length".to_owned(),
            ));
        }
        reference_medians(&medians, strokes.len()).map_err(|error| {
            DbError::Decode(format!("Invalid stroke-reference geometry: {error:?}"))
        })?;
        Ok(GlyphReference { strokes, medians })
    }
}
