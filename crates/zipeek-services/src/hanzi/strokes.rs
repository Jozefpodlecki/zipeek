use zipeek_handwriting::{RecognitionReference, recognition_strokes};
use zipeek_hanzi_writing::recognition_reference_range;
use serde::Deserialize;
use serde_json::json;

use crate::dictionary::DbError;

use super::{
    HanziRepository,
    stroke_model::{GlyphReference, StrokeRow},
};

const STROKE_REFERENCE: &str = r#"
SELECT
    stroke_count,
    strokes_json,
    medians_json
FROM graphic_handwriting_references
WHERE character = ?
"#;

const RECOGNITION_REFERENCES: &str = r#"
SELECT
    character,
    medians_json
FROM graphic_handwriting_references
WHERE stroke_count BETWEEN ? AND ?
ORDER BY character
"#;

#[derive(Deserialize)]
struct RecognitionStrokeReference {
    pub character: String,
    pub medians_json: String,
}

impl HanziRepository {
    pub async fn stroke_reference(&self, character: char) -> Result<GlyphReference, DbError> {
        let rows: Vec<StrokeRow> = self
            .0
            .query(STROKE_REFERENCE, vec![json!(character.to_string())])
            .await?;
        let row = rows.into_iter().next().ok_or_else(|| {
            DbError::Decode(format!("No dictionary stroke reference for {character}"))
        })?;
        row.decode()
    }

    pub async fn recognition_stroke_references(
        &self,
        stroke_count: usize,
    ) -> Result<Vec<RecognitionReference>, DbError> {
        let (minimum, maximum) = recognition_reference_range(stroke_count);
        let rows: Vec<RecognitionStrokeReference> = self.0
            .query(RECOGNITION_REFERENCES, vec![json!(minimum), json!(maximum)])
            .await?;
        Ok(rows.into_iter().filter_map(|row| {
            let points = serde_json::from_str::<Vec<Vec<[f64; 2]>>>(&row.medians_json).ok()?;
            let strokes = recognition_strokes(&points).ok()?;
            Some(RecognitionReference { label: row.character, strokes })
        }).collect())
    }
}
