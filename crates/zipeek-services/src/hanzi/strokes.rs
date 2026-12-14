use zipeek_hanzi_writing::{RecognitionReference, recognition_strokes};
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
FROM character_stroke_references
WHERE character = ?
"#;

const RECOGNITION_REFERENCES: &str = r#"
SELECT
    character,
    medians_json
FROM character_stroke_references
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
        let minimum = stroke_count.saturating_sub(1);
        let maximum = stroke_count.saturating_add(1).min(32);
        let rows: Vec<RecognitionStrokeReference> = self.0
            .query(RECOGNITION_REFERENCES, vec![json!(minimum), json!(maximum)])
            .await?;
        Ok(rows.into_iter().filter_map(|row| {
            let points = serde_json::from_str::<Vec<Vec<[f64; 2]>>>(&row.medians_json).ok()?;
            let strokes = recognition_strokes(&points).ok()?;
            Some(RecognitionReference { character: row.character, strokes })
        }).collect())
    }
}
