use crate::dictionary::{DbError, WordRowError};
use serde::Deserialize;
use serde_json::json;
use zipeek_core::WordId;

use crate::materials::MaterialRadical;
use zipeek_db::dictionary::MeaningSelection;

use super::SimulatorRepository;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SimulatorCharacter {
    pub character: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatorVocabulary {
    pub id: WordId,
    pub headword: String,
}

#[derive(Deserialize)]
struct VocabularyRow {
    id: u32,
    simplified: String,
}

impl TryFrom<VocabularyRow> for SimulatorVocabulary {
    type Error = DbError;

    fn try_from(row: VocabularyRow) -> Result<Self, DbError> {
        let id = WordId::try_from(i64::from(row.id)).map_err(|source| DbError::InvalidRow {
            id: row.id,
            source: source.into(),
        })?;
        if row.simplified.trim().is_empty() {
            return Err(DbError::InvalidRow {
                id: row.id,
                source: WordRowError::BlankHeadword,
            });
        }
        Ok(Self {
            id,
            headword: row.simplified,
        })
    }
}

impl SimulatorRepository {
    pub async fn simulator_radicals(&self, limit: usize) -> Result<Vec<MaterialRadical>, DbError> {
        self.0
            .query(
                r#"
SELECT CAST(category_key AS INTEGER) AS radical_number, label AS radical_glyph
FROM graphic_index_categories
WHERE scheme_code = 'kangxi'
ORDER BY radical_number
LIMIT ?
"#,
                vec![json!(limit)],
            )
            .await
    }
    pub async fn simulator_vocabulary(
        &self,
        limit: usize,
    ) -> Result<Vec<SimulatorVocabulary>, DbError> {
        let meaning = MeaningSelection::First.expression();
        let rows: Vec<VocabularyRow> = self
            .0
            .query(
                &format!(
                    r#"
                SELECT w.id, w.simplified
                FROM lexical_entries AS w
                WHERE {meaning} IS NOT NULL
                ORDER BY w.id
                LIMIT ?
            "#
                ),
                vec![json!(limit)],
            )
            .await?;
        rows.into_iter()
            .map(SimulatorVocabulary::try_from)
            .collect()
    }

    pub async fn simulator_characters(
        &self,
        limit: usize,
    ) -> Result<Vec<SimulatorCharacter>, DbError> {
        self.0
            .query(
                r#"
                SELECT r.text AS character
                FROM lexical_graphic_units u
                JOIN graphic_unit_representations r ON r.unit_id = u.unit_id AND r.ordinal = 1
                WHERE r.unicode_scalar BETWEEN 13312 AND 40959
                   OR r.unicode_scalar BETWEEN 131072 AND 195103
                ORDER BY r.unicode_scalar, r.text
                LIMIT ?
            "#,
                vec![json!(limit)],
            )
            .await
    }
}
