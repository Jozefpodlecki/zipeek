use std::collections::{BTreeMap, BTreeSet};

use serde::Deserialize;
use serde_json::json;
use zipeek_core::Word;
use zipeek_db::{SelectQuery, SqlColumn, SqlFragment};
use zipeek_exercises::{
    local_quiz::{QuizWord, gloss_index},
    practice_draft::DictionaryFilters,
};

use super::PracticeRepository;
use crate::platform::database::queries::DbError;

const PROJECTION: &str = r#"
    s.entry_id,
    s.id AS sense_id,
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
    gloss: String,
    parts_of_speech: Option<String>,
    categories: Option<String>,
}

impl GlossRow {
    fn into_quiz_word(self, word: &Word, filters: Option<&DictionaryFilters>) -> QuizWord {
        let parts_of_speech = self
            .parts_of_speech
            .as_deref()
            .unwrap_or_default()
            .split(',')
            .filter(|code| !code.is_empty())
            .filter(|code| {
                filters.is_none_or(|filter| {
                    filter.parts_of_speech.is_empty() || filter.parts_of_speech.contains(*code)
                })
            })
            .map(str::to_owned)
            .collect();
        QuizWord {
            id: word.id.as_i32(),
            hanzi: word.simplified.clone(),
            pinyin: word.pinyin.clone(),
            meaning: self.gloss.trim().to_owned(),
            sense_id: Some(self.sense_id),
            parts_of_speech,
            categories: self
                .categories
                .as_deref()
                .unwrap_or_default()
                .split(',')
                .filter(|slug| !slug.is_empty())
                .map(str::to_owned)
                .collect(),
        }
    }
}

impl PracticeRepository {
    /// Select one reviewed gloss per word using a stable exercise seed.
    pub async fn quiz_vocabulary(
        &self,
        words: &[Word],
        filters: Option<&DictionaryFilters>,
        seed: u64,
    ) -> Result<Vec<QuizWord>, DbError> {
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let ids = words
            .iter()
            .map(|word| word.id.as_i32())
            .collect::<BTreeSet<_>>();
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
        if let Some(filters) = filters {
            if !filters.categories.is_empty() {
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
                    filters.categories.iter().map(|code| json!(code)),
                ));
            }
            if !filters.parts_of_speech.is_empty() {
                query.filter(SqlFragment::membership(
                    r#"EXISTS (
    SELECT 1
    FROM lexical_sense_pos p
    WHERE p.sense_id = s.id
      AND p.code IN "#,
                    "\n)",
                    filters.parts_of_speech.iter().map(|code| json!(code)),
                ));
            }
        }
        query.order_by(SqlFragment::new(
            "s.entry_id, s.sense_order, g.gloss_order",
            [],
        ));
        let statement = query.select(PROJECTION);
        let rows: Vec<GlossRow> = self.0.query(&statement.sql, statement.parameters).await?;
        let mut by_word = BTreeMap::<u32, Vec<GlossRow>>::new();
        for row in rows {
            by_word.entry(row.entry_id).or_default().push(row);
        }
        Ok(words
            .iter()
            .filter_map(|word| {
                let mut candidates = by_word.remove(&(word.id.as_i32() as u32))?;
                let index = gloss_index(seed, word.id.as_i32(), candidates.len())?;
                Some(candidates.swap_remove(index).into_quiz_word(word, filters))
            })
            .collect())
    }
}
