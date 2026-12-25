use zipeek_db::dictionary::*;
use zipeek_db::practice::sql::*;

use crate::dictionary::DbError;

use super::PracticeRepository;
use serde::Deserialize;
use serde_json::json;
use std::collections::BTreeSet;
use zipeek_core::*;
use zipeek_db::{SelectQuery, SqlFragment, SqlStatement, dictionary::LexicalEntries};
use zipeek_exercises::practice_draft::DictionaryFilters;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct PracticeCategoryChoice {
    pub slug: String,
    pub label: String,
    pub parent_label: Option<String>,
}

fn eligible_query(mut query: SelectQuery) -> SelectQuery {
    query.filter(SqlFragment::new(
        format!("{} IS NOT NULL", MeaningSelection::First.expression()),
        [],
    ));
    query
}

fn ordered_query() -> SelectQuery {
    let mut query = SelectQuery::from_table(LexicalEntries::BROWSE);
    query.order_by(LexicalEntries::BROWSE_ID.asc());
    query
}

impl PracticeRepository {
    pub(super) async fn visual_words(
        &self,
        filters: Option<&DictionaryFilters>,
        ids: Option<&BTreeSet<WordId>>,
        exclusions: &BTreeSet<WordId>,
        seed: u64,
    ) -> Result<Vec<Word>, DbError> {
        if ids.is_some_and(BTreeSet::is_empty) {
            return Ok(Vec::new());
        }
        let mut query = if let Some(filters) = filters {
            filtered_query(filters)?
        } else {
            SelectQuery::from_table(LexicalEntries::BROWSE)
        };
        if let Some(ids) = ids {
            query.filter(
                LexicalEntries::BROWSE_ID.in_values(ids.iter().map(|id| json!(id.as_i32()))),
            );
        }
        if !exclusions.is_empty() {
            query.filter(
                LexicalEntries::BROWSE_ID
                    .not_in_values(exclusions.iter().map(|id| json!(id.as_i32()))),
            );
        }
        let empty = BTreeSet::new();
        let categories = json!(filters.map_or(&empty, |filters| &filters.categories)).to_string();
        let pos = json!(filters.map_or(&empty, |filters| &filters.parts_of_speech)).to_string();
        query.filter(SqlFragment::new(
            assessed_visual_entry_membership_sql(),
            [json!(categories), json!(categories), json!(pos), json!(pos)],
        ));
        query.order_by(SqlFragment::new(
            SEEDED_SAMPLE_ORDER,
            [json!(seed.to_string())],
        ));
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        query.limit(zipeek_exercises::image_questions::ASSESSED_VISUAL_SEARCH_LIMIT as u32);
        self.eligible_words(query).await
    }

    async fn eligible_words(&self, query: SelectQuery) -> Result<Vec<Word>, DbError> {
        let statement = eligible_query(query).select("w.*");
        self.0
            .words_with_meaning(
                &statement.sql,
                statement.parameters,
                MeaningSelection::First,
            )
            .await
    }

    pub async fn practice_eligible_from_query(
        &self,
        statement: SqlStatement,
    ) -> Result<Vec<Word>, DbError> {
        let mut query = SelectQuery::from_fragment(SqlFragment::new(
            format!("({}) AS w", statement.sql),
            statement.parameters,
        ));
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        self.eligible_words(query).await
    }

    pub async fn practice_eligible_words_by_ids(
        &self,
        ids: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = ordered_query();
        query.filter(LexicalEntries::BROWSE_ID.in_values(ids.iter().map(|id| json!(id.as_i32()))));
        self.eligible_words(query).await
    }

    pub async fn practice_eligible_words_in_filtered_set(
        &self,
        filters: &DictionaryFilters,
        ids: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut query = filtered_query(filters)?;
        query.filter(LexicalEntries::BROWSE_ID.in_values(ids.iter().map(|id| json!(id.as_i32()))));
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        self.eligible_words(query).await
    }

    pub async fn practice_eligible_words_for_filters(
        &self,
        filters: &DictionaryFilters,
        limit: u32,
        seed: Option<u64>,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        let mut query = filtered_query(filters)?;
        validate_limit(limit)?;
        if !exclusions.is_empty() {
            query.filter(
                LexicalEntries::BROWSE_ID
                    .not_in_values(exclusions.iter().map(|id| json!(id.as_i32()))),
            );
        }
        query.filter(SqlFragment::new(SAMPLE_WRITTEN_ELIGIBILITY, []));
        query.filter(SqlFragment::new(
            format!(
                "trim(split_part({}, '|', 1)) <> ''",
                MeaningSelection::First.expression()
            ),
            [],
        ));
        // Rank the entire eligible population before applying the bound.
        // Bind the seed as text to preserve all 64 bits across the JS bridge.
        query.order_by(match seed {
            Some(seed) => SqlFragment::new(SEEDED_SAMPLE_ORDER, [json!(seed.to_string())]),
            None => SqlFragment::new("random()", []),
        });
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        query.limit(limit);
        self.eligible_words(query).await
    }

    pub(super) async fn practice_candidate_page(
        &self,
        filters: &DictionaryFilters,
        exclusions: &BTreeSet<WordId>,
        seed: u64,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        validate_limit(limit)?;
        let mut query = filtered_query(filters)?;
        if !exclusions.is_empty() {
            query.filter(
                LexicalEntries::BROWSE_ID
                    .not_in_values(exclusions.iter().map(|id| json!(id.as_i32()))),
            );
        }
        query.order_by(SqlFragment::new(
            SEEDED_SAMPLE_ORDER,
            [json!(seed.to_string())],
        ));
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        query.paginate(limit, offset);
        self.eligible_words(query).await
    }

    pub async fn practice_exact_pool_for_filters(
        &self,
        filters: &DictionaryFilters,
        exclusions: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        let mut query = filtered_query(filters)?;
        if !exclusions.is_empty() {
            query.filter(
                LexicalEntries::BROWSE_ID
                    .not_in_values(exclusions.iter().map(|id| json!(id.as_i32()))),
            );
        }
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        self.eligible_words(query).await
    }

    pub async fn practice_words_for_filters(
        &self,
        filters: &DictionaryFilters,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        validate_limit(limit)?;
        let mut query = filtered_query(filters)?;
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        query.limit(limit);
        let statement = query.select("w.*");
        self.0.words(&statement.sql, statement.parameters).await
    }

    pub async fn crossword_words_for_filters(
        &self,
        filters: &DictionaryFilters,
    ) -> Result<Vec<Word>, DbError> {
        let mut query = filtered_query(filters)?;
        query.filter(SqlFragment::new(
            "w.hanzi_count = w.character_count AND w.character_count BETWEEN 2 AND 5",
            [],
        ));
        query.order_by(SqlFragment::new("hash(w.id)", []));
        query.limit(1024);
        let statement = query.select("w.*");
        self.0.words(&statement.sql, statement.parameters).await
    }

    pub async fn character_hunt_words_for_filters(
        &self,
        filters: &DictionaryFilters,
    ) -> Result<Vec<Word>, DbError> {
        let mut query = filtered_query(filters)?;
        query.filter(SqlFragment::new(
            "w.hanzi_count = w.character_count AND w.character_count BETWEEN 2 AND 3",
            [],
        ));
        query.order_by(LexicalEntries::BROWSE_ID.asc());
        query.limit(1024);
        let statement = query.select("w.*");
        self.0.words(&statement.sql, statement.parameters).await
    }

    pub async fn practice_matching_count(
        &self,
        filters: &DictionaryFilters,
    ) -> Result<usize, DbError> {
        let statement = LexicalEntries::matching_count(filtered_query(filters)?);
        let rows: Vec<VocabularyCount> = self.0.query(&statement.sql, statement.parameters).await?;
        match rows.as_slice() {
            [row] => Ok(row.count),
            _ => Err(DbError::Decode("Expected one vocabulary count".into())),
        }
    }

    pub async fn practice_existing_words(
        &self,
        ids: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let statement = LexicalEntries::selected_words(ids);
        self.0.words(&statement.sql, statement.parameters).await
    }

    pub async fn practice_matching_ids_in_filters(
        &self,
        filters: &DictionaryFilters,
        ids: &BTreeSet<WordId>,
    ) -> Result<BTreeSet<WordId>, DbError> {
        if ids.is_empty() {
            return Ok(BTreeSet::new());
        }
        let statement = LexicalEntries::selected_identities(filtered_query(filters)?, ids);
        let rows: Vec<VocabularyIdentity> =
            self.0.query(&statement.sql, statement.parameters).await?;
        rows.into_iter()
            .map(|row| WordId::try_from(row.id).map_err(|error| DbError::Decode(error.to_string())))
            .collect()
    }

    pub async fn practice_filter_count(&self, filters: &DictionaryFilters) -> Result<u32, DbError> {
        #[derive(Deserialize)]
        struct CountRow {
            count: u32,
        }
        let statement = eligible_query(filtered_query(filters)?)
            .select("CAST(count(DISTINCT w.id) AS UINTEGER) AS count");
        let rows: Vec<CountRow> = self.0.query(&statement.sql, statement.parameters).await?;
        match rows.as_slice() {
            [row] => Ok(row.count),
            _ => Err(DbError::Decode(
                "Expected one filtered vocabulary count".to_owned(),
            )),
        }
    }

    pub async fn practice_category_catalogue(
        &self,
    ) -> Result<Vec<PracticeCategoryChoice>, DbError> {
        let rows: Vec<PracticeCategoryChoice> = self.0.query(CATEGORY_CATALOGUE, vec![]).await?;
        if rows.len() > 4096 {
            return Err(DbError::Decode(
                "Practice category catalogue exceeds its supported size".into(),
            ));
        }
        Ok(rows)
    }
}

fn validate_limit(limit: u32) -> Result<(), DbError> {
    if !(1..=128).contains(&limit) {
        return Err(DbError::Decode(
            "Practice vocabulary sample must contain 1–128 words".to_owned(),
        ));
    }
    Ok(())
}

fn filtered_query(filters: &DictionaryFilters) -> Result<SelectQuery, DbError> {
    if filters.hsk.is_empty() && filters.categories.is_empty() && filters.parts_of_speech.is_empty()
    {
        return Err(DbError::Decode(
            "Choose an HSK band, category or part of speech".to_owned(),
        ));
    }
    if filters.hsk.len() > 16 {
        return Err(DbError::Decode("Too many HSK bands".to_owned()));
    }
    validate_codes(&filters.categories)?;
    validate_codes(&filters.parts_of_speech)?;

    let mut query = SelectQuery::from_table(LexicalEntries::BROWSE);
    if !filters.hsk.is_empty() {
        let mut bands = Vec::new();
        for band in &filters.hsk {
            let (system, maximum) = match band.system {
                2 => ("hsk2", 6),
                3 => ("hsk3", 7),
                _ => return Err(DbError::Decode("Invalid HSK system".to_owned())),
            };
            if band.level == 0 || band.level > maximum {
                return Err(DbError::Decode("Invalid HSK level".to_owned()));
            }
            bands.push(SqlFragment::new(
                "(CASE ? WHEN 'hsk2' THEN w.hsk2_level WHEN 'hsk3' THEN w.hsk3_level END = ?)",
                [json!(system), json!(band.level)],
            ));
        }
        query.filter(SqlFragment::any(bands));
    }
    if !filters.categories.is_empty() {
        query.filter(SqlFragment::membership(
            r#"EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_categories AS sc ON sc.sense_id = s.id
    JOIN categories AS c ON c.id = sc.category_id
    WHERE s.entry_id = w.id
      AND c.slug IN (
          SELECT descendant_slug
          FROM category_ancestry
          WHERE ancestor_slug IN "#,
            "\n      )\n)",
            filters.categories.iter().map(|code| json!(code)),
        ));
    }
    if !filters.parts_of_speech.is_empty() {
        query.filter(SqlFragment::membership(
            r#"EXISTS (
    SELECT 1
    FROM lexical_senses AS s
    JOIN lexical_sense_pos AS p ON p.sense_id = s.id
    WHERE s.entry_id = w.id
      AND p.code IN "#,
            "\n)",
            filters.parts_of_speech.iter().map(|code| json!(code)),
        ));
    }
    Ok(query)
}

fn validate_codes(codes: &BTreeSet<String>) -> Result<(), DbError> {
    if codes.len() > 64
        || codes.iter().any(|code| {
            code.is_empty()
                || code.len() > 64
                || !code
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        })
    {
        return Err(DbError::Decode(
            "Invalid practice category or PoS code".to_owned(),
        ));
    }
    Ok(())
}
