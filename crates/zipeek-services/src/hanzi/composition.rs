use crate::dictionary::DbError;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeSet;
use zipeek_core::hanzi_composition::{
    ComponentSlot, Decomposition, SlotBounds, is_component_glyph,
};

use super::HanziRepository;

#[derive(Deserialize)]
struct LayoutRow {
    character: String,
    slots_json: String,
}

#[derive(Deserialize)]
struct SlotRow {
    glyph: String,
    bounds: [u16; 4],
}

#[derive(Deserialize)]
struct GlyphRow {
    glyph: String,
}

fn glyph(text: &str) -> Option<char> {
    let mut chars = text.chars();
    let first = chars.next()?;
    (chars.next().is_none() && is_component_glyph(first)).then_some(first)
}

impl LayoutRow {
    fn decode(self) -> Result<Decomposition, DbError> {
        let error = || DbError::Decode(format!("Invalid Hanzi layout for {}", self.character));
        let character = glyph(&self.character).ok_or_else(error)?;
        let slots: Vec<SlotRow> = serde_json::from_str(&self.slots_json).map_err(|_| error())?;
        let slots = slots
            .into_iter()
            .map(|slot| {
                let [x, y, w, h] = slot.bounds;
                Ok(ComponentSlot {
                    glyph: glyph(&slot.glyph).ok_or_else(error)?,
                    bounds: SlotBounds::new(x, y, w, h).ok_or_else(error)?,
                })
            })
            .collect::<Result<Vec<_>, DbError>>()?;
        Decomposition::new(character, slots).ok_or_else(error)
    }
}

pub struct HanziCatalogue {
    pub layouts: Vec<Decomposition>,
    pub distractors: Vec<char>,
}

impl HanziRepository {
    pub async fn build_hanzi_catalogue(
        &self,
        characters: &BTreeSet<char>,
    ) -> Result<HanziCatalogue, DbError> {
        let characters: Vec<_> = characters
            .iter()
            .filter(|&&c| is_component_glyph(c))
            .collect();
        let mut layouts = Vec::new();
        for chunk in characters.chunks(128) {
            let placeholders = vec!["?"; chunk.len()].join(",");
            let sql = format!(
                "SELECT character, slots_json FROM hanzi_build_layouts WHERE character IN ({placeholders}) ORDER BY character"
            );
            let rows: Vec<LayoutRow> = self
                .0
                .query(&sql, chunk.iter().map(|c| json!(c.to_string())).collect())
                .await?;
            for row in rows {
                layouts.push(row.decode()?);
            }
        }
        if layouts.is_empty() {
            return Ok(HanziCatalogue {
                layouts,
                distractors: Vec::new(),
            });
        }
        let rows: Vec<GlyphRow> = self
            .0
            .query(
                r#"
SELECT DISTINCT r.text AS glyph
FROM graphic_decomposition_members m
JOIN graphic_unit_representations r ON r.unit_id = m.component_unit_id AND r.ordinal = 1
WHERE length(r.text) = 1
ORDER BY glyph
"#,
                vec![],
            )
            .await?;
        Ok(HanziCatalogue {
            layouts,
            distractors: rows
                .into_iter()
                .filter_map(|row| glyph(&row.glyph))
                .collect(),
        })
    }
}
