use serde_json::json;

use super::{Database, DbError, GlyphReference, stroke_reference::StrokeRow};

impl Database {
    pub async fn stroke_reference(&self, character: char) -> Result<GlyphReference, DbError> {
        let rows: Vec<StrokeRow> = self.query("SELECT stroke_count, strokes_json, medians_json FROM character_stroke_references WHERE character = ?", vec![json!(character.to_string())]).await?;
        let row = rows.into_iter().next().ok_or_else(|| {
            DbError::Decode(format!("No dictionary stroke reference for {character}"))
        })?;
        row.decode()
    }
}
