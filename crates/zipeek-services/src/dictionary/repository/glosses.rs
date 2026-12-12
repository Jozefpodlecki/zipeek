use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::json;
use zipeek_db::{SelectQuery, SqlColumn, SqlFragment};

use super::DictionaryRepository;
use crate::dictionary::DbError;

const PROJECTION: &str = r#"
    s.entry_id,
    s.id AS sense_id,
    s.sense_order,
    g.gloss,
    (
        SELECT string_agg(p.code, ',' ORDER BY p.code)
        FROM lexical_sense_pos p
        WHERE p.sense_id = s.id
    ) AS parts_of_speech,
    (
        SELECT string_agg(c.slug, ',' ORDER BY c.slug)
        FROM lexical_sense_categories sc
        JOIN categories c ON c.id = sc.category_id
        WHERE sc.sense_id = s.id
    ) AS categories"#;

#[derive(Deserialize)]
struct GlossRow {
    entry_id: u32,
    sense_id: u32,
    sense_order: i32,
    gloss: String,
    parts_of_speech: Option<String>,
    categories: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexicalGloss {
    pub entry_id: u32,
    pub sense_id: u32,
    pub sense_order: i32,
    pub gloss: String,
    pub parts_of_speech: Vec<String>,
    pub categories: Vec<String>,
}

impl DictionaryRepository<'_> {
    pub async fn lexical_glosses(
        &self,
        ids: &BTreeSet<i32>,
        categories: &BTreeSet<String>,
        parts_of_speech: &BTreeSet<String>,
    ) -> Result<Vec<LexicalGloss>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = SelectQuery::from("lexical_senses s");
        query.join(SqlFragment::new(
            r#"
JOIN lexical_glosses g
    ON g.sense_id = s.id
"#,
            [],
        ));
        query.filter(SqlColumn::new("s.entry_id").in_values(ids.iter().map(|id| json!(id))));
        query.filter(SqlFragment::new(
            "length(trim(g.gloss)) BETWEEN 1 AND 160",
            [],
        ));
        {
            if !categories.is_empty() {
                query.filter(SqlFragment::membership(
                    r#"EXISTS (
    SELECT 1
    FROM lexical_sense_categories sc
    JOIN categories c
        ON c.id = sc.category_id
    JOIN category_ancestry a
        ON a.descendant_slug = c.slug
    WHERE sc.sense_id = s.id
      AND a.ancestor_slug IN "#,
                    "\n)",
                    categories.iter().map(|code| json!(code)),
                ));
            }
            if !parts_of_speech.is_empty() {
                query.filter(SqlFragment::membership(
                    r#"EXISTS (
    SELECT 1
    FROM lexical_sense_pos p
    WHERE p.sense_id = s.id
      AND p.code IN "#,
                    "\n)",
                    parts_of_speech.iter().map(|code| json!(code)),
                ));
            }
        }
        query.order_by(SqlFragment::new(
            "s.entry_id, s.sense_order, g.gloss_order",
            [],
        ));
        let statement = query.select(PROJECTION);
        let rows: Vec<GlossRow> = self.0.query(&statement.sql, statement.parameters).await?;
        Ok(rows
            .into_iter()
            .map(|row| LexicalGloss {
                entry_id: row.entry_id,
                sense_id: row.sense_id,
                sense_order: row.sense_order,
                gloss: row.gloss.trim().to_owned(),
                parts_of_speech: split_codes(row.parts_of_speech.as_deref())
                    .filter(|code| parts_of_speech.is_empty() || parts_of_speech.contains(*code))
                    .map(str::to_owned)
                    .collect(),
                categories: split_codes(row.categories.as_deref())
                    .map(str::to_owned)
                    .collect(),
            })
            .collect())
    }
}

fn split_codes(value: Option<&str>) -> impl Iterator<Item = &str> {
    value
        .unwrap_or_default()
        .split(',')
        .filter(|code| !code.is_empty())
}
