use serde::Deserialize;
use serde_json::json;

use crate::platform::database::queries::DbError;

use super::CourseRepository;

pub const REGION_COUNT: usize = 100;
pub const CHARACTER_PAGE_SIZE: usize = 60;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CourseCharacter {
    pub character: String,
    pub unicode_scalar: i32,
    pub radical_number: Option<i32>,
    pub stroke_count: Option<i32>,
    pub pinyin: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct CourseRadical {
    pub radical_number: i32,
    pub radical_glyph: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CharacterRegionPage {
    pub count: usize,
    pub characters: Vec<CourseCharacter>,
    pub radicals: Vec<CourseRadical>,
}

#[derive(Deserialize)]
struct CountRow {
    total: i64,
}

const CHARACTER_REGION: &str = r#"
    WITH assignments AS (
        SELECT character, MIN(radical_number) AS radical_number
        FROM character_radicals
        GROUP BY character
    ), region_items AS (
        SELECT c.character, c.unicode_scalar, a.radical_number,
               CASE WHEN a.radical_number IS NULL THEN c.unicode_scalar % 100
                    ELSE CAST(FLOOR((a.radical_number - 1) * 100.0 / 214.0) AS INTEGER)
               END AS region_index
        FROM characters c LEFT JOIN assignments a ON c.character = a.character
    )
"#;

impl CourseRepository {
    pub async fn character_region_page(
        &self,
        region: usize,
        page: usize,
    ) -> Result<CharacterRegionPage, DbError> {
        if region >= REGION_COUNT || page > 10000 {
            return Err(DbError::Decode(
                "Invalid character region or page".to_owned(),
            ));
        }
        let parameters = vec![json!(region as i32)];
        let counts: Vec<CountRow> = self.0.query(
            &format!("{CHARACTER_REGION} SELECT COUNT(*) AS total FROM region_items WHERE region_index = ?"),
            parameters.clone(),
        ).await?;
        let count = counts.first().map_or(0, |row| row.total.max(0) as usize);
        let offset = page.saturating_mul(CHARACTER_PAGE_SIZE);
        let characters = self.0.query(
            &format!("{CHARACTER_REGION}
                SELECT r.character, r.unicode_scalar, r.radical_number,
                       (SELECT MIN(sc.stroke_count) FROM character_stroke_counts sc WHERE sc.character = r.character) AS stroke_count,
                       (SELECT MIN(cr.pinyin_numeric) FROM character_readings cr WHERE cr.character = r.character) AS pinyin
                FROM region_items r WHERE r.region_index = ?
                ORDER BY r.unicode_scalar LIMIT ? OFFSET ?"),
            vec![json!(region as i32), json!(CHARACTER_PAGE_SIZE as i32), json!(offset as i64)],
        ).await?;
        let radicals: Vec<CourseRadical> = self
            .0
            .query(
                r#"
SELECT radical_number, radical_glyph
FROM radicals
WHERE CAST(FLOOR((radical_number - 1) * 100.0 / 214.0) AS INTEGER) = ?
ORDER BY radical_number
"#,
                parameters,
            )
            .await?;
        Ok(CharacterRegionPage {
            count,
            characters,
            radicals,
        })
    }
}
