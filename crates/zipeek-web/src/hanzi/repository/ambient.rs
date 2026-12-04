use serde::Deserialize;

use crate::platform::database::queries::DbError;

use super::HanziRepository;

const AMBIENT_POOL_LIMIT: u32 = 256;

#[derive(Deserialize)]
struct CharacterRow {
    character: String,
}

impl HanziRepository {
    pub async fn ambient_characters(&self) -> Result<Vec<String>, DbError> {
        let rows: Vec<CharacterRow> = self
            .0
            .query(
                r#"
SELECT wc.character
FROM word_characters wc
JOIN lexical_entries e ON e.id = wc.word_id
GROUP BY wc.character
ORDER BY MIN(e.hsk3_level) NULLS LAST,
         MIN(e.frequency_rank) NULLS LAST,
         COUNT(DISTINCT e.id) DESC,
         wc.character
LIMIT ?
"#,
                vec![serde_json::json!(AMBIENT_POOL_LIMIT)],
            )
            .await?;
        rows.into_iter()
            .map(|row| {
                if row.character.chars().count() != 1 {
                    return Err(DbError::Decode(format!(
                        "Invalid ambient character: {}",
                        row.character,
                    )));
                }
                Ok(row.character)
            })
            .collect()
    }
}
