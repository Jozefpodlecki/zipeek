use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::json;
use zipeek_application::practice::GraphicMaterialCoverage;
use zipeek_application::practice::session::*;
use zipeek_core::Word;

use crate::dictionary::DbError;

use super::PracticeRepository;

#[derive(Deserialize)]
struct CharacterRow {
    character: String,
}

impl PracticeRepository {
    pub async fn graphic_material_coverage(
        &self,
        words: &[Word],
        requirements: &SessionRequirements,
    ) -> Result<Vec<GraphicMaterialCoverage>, DbError> {
        if requirements.graphics().is_empty() {
            return Ok(Vec::new());
        }
        let characters: BTreeSet<_> = words
            .iter()
            .flat_map(|word| word.simplified.chars())
            .collect();
        let required: BTreeSet<_> = requirements
            .graphics()
            .values()
            .flatten()
            .copied()
            .collect();
        let mut references = BTreeMap::new();
        for capability in required {
            references.insert(
                capability,
                self.graphic_reference_characters(capability, &characters)
                    .await?,
            );
        }
        Ok(requirements
            .graphics()
            .iter()
            .map(|(exercise, capabilities)| {
                let covered_words = words
                    .iter()
                    .filter(|word| {
                        capabilities.iter().all(|capability| {
                            word.simplified.chars().any(|character| {
                                references
                                    .get(capability)
                                    .is_some_and(|available| available.contains(&character))
                            })
                        })
                    })
                    .count();
                GraphicMaterialCoverage {
                    exercise_id: (*exercise).to_owned(),
                    covered_words,
                }
            })
            .collect())
    }

    async fn graphic_reference_characters(
        &self,
        capability: GraphicMaterialCapability,
        characters: &BTreeSet<char>,
    ) -> Result<BTreeSet<char>, DbError> {
        let requested: Vec<_> = characters.iter().copied().collect();
        let mut covered = BTreeSet::new();
        for chunk in requested.chunks(256) {
            let placeholders = vec!["?"; chunk.len()].join(",");
            let sql = match capability {
                GraphicMaterialCapability::CharacterComponents => format!(
                    r#"
SELECT character FROM hanzi_build_layouts
WHERE character IN ({placeholders})
ORDER BY character
"#
                ),
                GraphicMaterialCapability::StrokeGeometry => format!(
                    r#"
SELECT selected.unit_id AS character
FROM graphic_handwriting_selections selected
JOIN graphic_glyphs glyph ON glyph.id = selected.glyph_id
JOIN graphic_strokes stroke ON stroke.glyph_id = glyph.id
WHERE selected.unit_id IN ({placeholders})
GROUP BY selected.unit_id, glyph.stroke_count
HAVING glyph.stroke_count > 0
   AND count(*) = glyph.stroke_count
   AND min(stroke.ordinal) = 1
   AND max(stroke.ordinal) = glyph.stroke_count
ORDER BY character
"#
                ),
            };
            let rows: Vec<CharacterRow> = self
                .0
                .query(
                    &sql,
                    chunk
                        .iter()
                        .map(|character| json!(character.to_string()))
                        .collect(),
                )
                .await?;
            for row in rows {
                let mut glyphs = row.character.chars();
                let character = glyphs
                    .next()
                    .filter(|character| glyphs.next().is_none() && chunk.contains(character))
                    .ok_or_else(|| {
                        DbError::Decode("Invalid graphic material coverage character".into())
                    })?;
                if !covered.insert(character) {
                    return Err(DbError::Decode(
                        "Duplicate graphic material coverage character".into(),
                    ));
                }
            }
        }
        Ok(covered)
    }
}
