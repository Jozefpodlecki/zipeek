use serde::Deserialize;

use crate::dictionary::DbError;

use super::HanziRepository;

const COVERAGE: &str = r#"
SELECT
    EXISTS (SELECT 1 FROM lexical_entries) AS lexical_entries,
    EXISTS (
        SELECT 1 FROM graphic_handwriting_selections selected
        JOIN graphic_glyphs glyph ON glyph.id = selected.glyph_id
        JOIN graphic_strokes stroke ON stroke.glyph_id = glyph.id
        WHERE glyph.stroke_count > 0
    ) AS handwriting_references
"#;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct HanziAvailability {
    lexical_entries: bool,
    handwriting_references: bool,
}

impl HanziAvailability {
    pub fn can_write(self) -> bool {
        self.lexical_entries && self.handwriting_references
    }

    pub fn can_recognize_strokes(self) -> bool {
        self.handwriting_references
    }
}

impl HanziRepository {
    pub async fn availability(&self) -> Result<HanziAvailability, DbError> {
        let rows: Vec<HanziAvailability> = self.0.query(COVERAGE, Vec::new()).await?;
        let [availability]: [HanziAvailability; 1] = rows
            .try_into()
            .map_err(|_| DbError::Decode("Expected one Hanzi availability row".into()))?;
        Ok(availability)
    }
}
