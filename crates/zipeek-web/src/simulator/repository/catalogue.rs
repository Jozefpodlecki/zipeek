use serde::Deserialize;
use serde_json::json;
use zipeek_core::Word;

use crate::courses::CourseRadical;
use zipeek_db::dictionary::MeaningSelection;

use crate::platform::database::queries::DbError;

use super::SimulatorRepository;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct SimulatorCharacter {
    pub character: String,
}

impl SimulatorRepository {
    pub async fn simulator_radicals(&self, limit: usize) -> Result<Vec<CourseRadical>, DbError> {
        self.0
            .query(
                r#"
SELECT radical_number,radical_glyph
FROM radicals
ORDER BY radical_number
LIMIT ?
"#,
                vec![json!(limit)],
            )
            .await
    }
    pub async fn simulator_vocabulary(&self, limit: usize) -> Result<Vec<Word>, DbError> {
        let meaning = MeaningSelection::First.expression();
        self.0.words_with_meaning(
            &format!("SELECT w.* FROM lexical_entries AS w WHERE {meaning} IS NOT NULL ORDER BY w.id LIMIT ?"),
            vec![json!(limit)], MeaningSelection::First,
        ).await
    }

    pub async fn simulator_characters(
        &self,
        limit: usize,
    ) -> Result<Vec<SimulatorCharacter>, DbError> {
        self.0
            .query(
                r#"
                SELECT character
                FROM characters
                WHERE unicode_scalar BETWEEN 13312 AND 40959
                   OR unicode_scalar BETWEEN 131072 AND 195103
                ORDER BY unicode_scalar, character
                LIMIT ?
            "#,
                vec![json!(limit)],
            )
            .await
    }
}
