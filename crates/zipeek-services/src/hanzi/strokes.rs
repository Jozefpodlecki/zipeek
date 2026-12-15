use serde::Deserialize;
use serde_json::json;
use thiserror::Error;
use zipeek_handwriting::{GeometryError, RecognitionError, RecognitionReference, recognition_strokes};
use zipeek_hanzi_writing::practice::StrokeStudy;
use zipeek_hanzi_writing::{rank_recognition, recognition_reference_range};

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

#[derive(Debug, Error)]
pub enum StrokeStudyError {
    #[error("No character selected")]
    EmptySelection,
    #[error("Select one character at a time")]
    MultipleCharacters,
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("{0}")]
    InvalidReference(String),
}

#[derive(Debug, Error)]
pub enum StrokeRecognitionError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("Invalid drawing: {0:?}")]
    InvalidDrawing(GeometryError),
    #[error(transparent)]
    Ranking(#[from] RecognitionError),
}

impl HanziRepository {
    pub async fn stroke_study(&self, character: &str) -> Result<StrokeStudy, StrokeStudyError> {
        let mut characters = character.chars();
        let hanzi = characters
            .next()
            .ok_or(StrokeStudyError::EmptySelection)?;
        if characters.next().is_some() {
            return Err(StrokeStudyError::MultipleCharacters);
        }
        let asset = self.stroke_reference(hanzi).await?;
        StrokeStudy::from_reference(asset.strokes, &asset.medians)
            .map_err(StrokeStudyError::InvalidReference)
    }

    pub async fn recognize_strokes(
        &self,
        input: &[Vec<[f64; 2]>],
    ) -> Result<Vec<String>, StrokeRecognitionError> {
        let references = self.recognition_stroke_references(input.len()).await?;
        let strokes = recognition_strokes(input).map_err(StrokeRecognitionError::InvalidDrawing)?;
        Ok(rank_recognition(&strokes, &references)?)
    }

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

    async fn recognition_stroke_references(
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
