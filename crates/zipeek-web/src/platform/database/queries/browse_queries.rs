use super::{Database, DbError};
use serde_json::{Value, json};
use zipeek_ai_protocol::starter_set;
use zipeek_core::{HskLevel, HskSystem, Word};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowseField {
    #[default]
    All,
    Hanzi,
    Pinyin,
    English,
    EnglishFts,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseSearch {
    pub text: String,
    pub field: BrowseField,
    pub hsk: Option<HskLevel>,
    pub part_of_speech: Vec<String>,
    pub categories: Vec<String>,
    pub word_set: Option<String>,
    pub saved_word_ids: Option<Vec<i32>>,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BrowsePage {
    pub words: Vec<Word>,
    pub total: u32,
}

impl Database {
    pub async fn browse_search(&self, request: &BrowseSearch) -> Result<BrowsePage, DbError> {
        #[derive(serde::Deserialize)]
        struct Count { count: u32 }
        let (filter_sql, filter_parameters) = browse_filter(request)?;
        let count_sql = format!("SELECT count(*) AS count {filter_sql}");
        let counts: Vec<Count> = self.query(&count_sql, filter_parameters).await?;
        let total = counts.first().map_or(0, |row| row.count);
        let (sql, parameters) = browse_query(request)?;
        Ok(BrowsePage { words: self.words(&sql, parameters).await?, total })
    }

    pub async fn english_full_text_search(
        &self,
        text: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        let text = text.trim();
        if text.is_empty() {
            return Ok(Vec::new());
        }
        if text.chars().count() > 128 || limit == 0 || limit > 100 {
            return Err(DbError::Decode(
                "Invalid English full-text search request".to_owned(),
            ));
        }
        let sql = "SELECT w.* FROM (SELECT word_id AS id, fts_main_word_search_documents.match_bm25(word_id, ?) AS score FROM word_search_documents) AS matches JOIN lexical_entries AS w ON w.id = matches.id WHERE matches.score IS NOT NULL ORDER BY matches.score DESC, w.id ASC LIMIT ?";
        self.words(sql, vec![json!(text), json!(limit)]).await
    }

    pub async fn write_hanzi_unified_search(&self, text: &str, _folded: &str, limit: u32) -> Result<Vec<Word>, DbError> {
        if text.trim().is_empty() { return Ok(Vec::new()); }
        let (sql, parameters) = browse_query(&BrowseSearch { text: text.to_owned(), limit, ..Default::default() })?;
        self.words(&sql, parameters).await
    }

    pub async fn write_hanzi_english_search(&self, text: &str, limit: u32) -> Result<Vec<Word>, DbError> {
        if text.trim().is_empty() { return Ok(Vec::new()); }
        let (sql, parameters) = browse_query(&BrowseSearch { text: text.to_owned(), field: BrowseField::English, limit, ..Default::default() })?;
        self.words(&sql, parameters).await
    }

}

fn browse_filter(request: &BrowseSearch) -> Result<(String, Vec<Value>), DbError> {
    if request.limit == 0 || request.limit > 100 {
        return Err(DbError::Decode(
            "Browse page size must be between 1 and 100".to_owned(),
        ));
    }
    let text = request.text.trim();
    if text.chars().count() > 128 {
        return Err(DbError::Decode(
            "Browse search is limited to 128 characters".to_owned(),
        ));
    }
    let mut sql = String::from("FROM lexical_entries AS w");
    let mut parameters = Vec::new();
    let ranked = !text.is_empty() && matches!(request.field, BrowseField::All | BrowseField::English | BrowseField::EnglishFts);
    if ranked {
        sql.push_str(" LEFT JOIN (SELECT word_id AS id, fts_main_word_search_documents.match_bm25(word_id, ?) AS score FROM word_search_documents) AS relevance ON relevance.id = w.id");
        parameters.push(json!(text));
        sql.push_str(" WHERE TRUE");
        if request.field == BrowseField::EnglishFts { sql.push_str(" AND relevance.score IS NOT NULL"); }
    } else {
        sql.push_str(" WHERE TRUE");
    }

    if !text.is_empty() {
        let hanzi = "EXISTS (SELECT 1 FROM word_search_keys k WHERE k.word_id=w.id AND (contains(k.simplified, ?) OR contains(k.traditional, ?)))";
        let pinyin = "EXISTS (SELECT 1 FROM word_search_keys k WHERE k.word_id=w.id AND ((? <> '' AND contains(k.pinyin_plain, ?)) OR (? <> '' AND contains(k.pinyin_numeric, ?))))";
        let english = "(relevance.score IS NOT NULL OR EXISTS (SELECT 1 FROM lexical_senses s JOIN lexical_glosses g ON g.sense_id=s.id WHERE s.entry_id=w.id AND contains(lower(g.gloss),lower(?))))";
        let numeric: String = zipeek_core::normalize_for_comparison(text).chars().filter(|c| c.is_ascii_alphanumeric()).collect();
        let plain: String = numeric.chars().filter(|c| c.is_ascii_alphabetic()).collect();
        let (plain, numeric) = if text.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) { (String::new(), String::new()) } else { (plain,numeric) };
        match request.field {
            BrowseField::All => {
                sql.push_str(" AND (");
                sql.push_str(hanzi);
                sql.push_str(" OR ");
                sql.push_str(pinyin);
                sql.push_str(" OR ");
                sql.push_str(english);
                sql.push(')');
                parameters.extend([json!(text), json!(text), json!(plain), json!(plain), json!(numeric), json!(numeric), json!(text)]);
            }
            BrowseField::Hanzi => {
                sql.push_str(" AND ");
                sql.push_str(hanzi);
                parameters.extend((0..2).map(|_| json!(text)));
            }
            BrowseField::Pinyin => {
                sql.push_str(" AND ");
                sql.push_str(pinyin);
                parameters.extend([json!(plain), json!(plain), json!(numeric), json!(numeric)]);
            }
            BrowseField::EnglishFts => {}
            BrowseField::English => {
                sql.push_str(" AND ");
                sql.push_str(english);
                parameters.push(json!(text));
            }
        }
    }

    if let Some(level) = request.hsk {
        let system = match level.system() {
            HskSystem::Hsk2 => "hsk2",
            HskSystem::Hsk3 => "hsk3",
        };
        sql.push_str(" AND CASE ? WHEN 'hsk2' THEN w.hsk2_level WHEN 'hsk3' THEN w.hsk3_level END = ?");
        parameters.push(json!(system));
        parameters.push(json!(level.as_i32()));
    }

    append_membership_filter(
        &mut sql,
        &mut parameters,
        &request.part_of_speech,
        "lexical_sense_pos",
        "code",
    )?;
    append_membership_filter(
        &mut sql,
        &mut parameters,
        &request.categories,
        "lexical_sense_categories",
        "category_slug",
    )?;

    if let Some(ids) = &request.saved_word_ids {
        if ids.len() > 1000 || ids.iter().any(|id| *id <= 0) {
            return Err(DbError::Decode("Invalid saved Word Set IDs".to_owned()));
        }
        if ids.is_empty() {
            sql.push_str(" AND FALSE");
        } else {
            let placeholders = vec!["?"; ids.len()].join(",");
            sql.push_str(&format!(" AND w.id IN ({placeholders})"));
            parameters.extend(ids.iter().map(|id| json!(id)));
        }
    }

    if let Some(id) = request.word_set.as_deref() {
        let set = starter_set(id)
            .ok_or_else(|| DbError::Decode("Unknown predefined Word Set".to_owned()))?;
        let placeholders = vec!["?"; set.vocabulary.len()].join(",");
        sql.push_str(&format!(" AND w.simplified IN ({placeholders})"));
        parameters.extend(set.vocabulary.iter().map(|word| json!(word)));
    }

    Ok((sql, parameters))
}

pub(super) fn browse_query(request: &BrowseSearch) -> Result<(String, Vec<Value>), DbError> {
    let (filter_sql, mut parameters) = browse_filter(request)?;
    let mut sql = format!("SELECT w.* {filter_sql}");
    let text = request.text.trim();
    if text.is_empty() {
        sql.push_str(" ORDER BY w.id ASC LIMIT ? OFFSET ?");
    } else {
        match request.field {
            BrowseField::EnglishFts => sql.push_str(" ORDER BY relevance.score DESC, w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?"),
            BrowseField::English => {
                sql.push_str(" ORDER BY CASE WHEN EXISTS (SELECT 1 FROM lexical_senses s JOIN lexical_glosses g ON g.sense_id=s.id WHERE s.entry_id = w.id AND lower(trim(g.gloss)) = lower(?)) THEN 0 WHEN EXISTS (SELECT 1 FROM lexical_senses s JOIN lexical_glosses g ON g.sense_id=s.id WHERE s.entry_id = w.id AND starts_with(lower(trim(g.gloss)), lower(?))) THEN 1 ELSE 2 END, relevance.score DESC NULLS LAST, w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?");
                parameters.push(json!(text));
                parameters.push(json!(text));
            }
            BrowseField::All | BrowseField::Hanzi => {
                sql.push_str(" ORDER BY CASE WHEN w.simplified = ? OR w.traditional = ? THEN 0 WHEN EXISTS (SELECT 1 FROM word_search_keys k WHERE k.word_id=w.id AND (k.simplified=? OR k.traditional=?)) THEN 1 ELSE 2 END,");
                parameters.extend((0..4).map(|_| json!(text)));
                if request.field == BrowseField::All { sql.push_str(" relevance.score DESC NULLS LAST,"); }
                sql.push_str(" w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?");
            }
            _ => sql.push_str(" ORDER BY w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?"),
        }
    }
    parameters.push(json!(request.limit));
    parameters.push(json!(request.offset));
    Ok((sql, parameters))
}

fn append_membership_filter(
    sql: &mut String,
    parameters: &mut Vec<Value>,
    codes: &[String],
    table: &'static str,
    column: &'static str,
) -> Result<(), DbError> {
    if codes.is_empty() {
        return Ok(());
    }
    if codes.len() > 64
        || codes.iter().any(|code| {
            code.is_empty()
                || code.len() > 64
                || !code
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        })
    {
        return Err(DbError::Decode("Invalid browse filter code".to_owned()));
    }
    let placeholders = vec!["?"; codes.len()].join(",");
    if table == "lexical_sense_categories" {
        sql.push_str(&format!(" AND EXISTS (SELECT 1 FROM lexical_senses s JOIN lexical_sense_categories m ON m.sense_id=s.id JOIN categories c ON c.id=m.category_id WHERE s.entry_id=w.id AND c.slug IN (SELECT descendant_slug FROM category_ancestry WHERE ancestor_slug IN ({placeholders})))"));
    } else {
        sql.push_str(&format!(" AND EXISTS (SELECT 1 FROM lexical_senses s JOIN {table} AS m ON m.sense_id=s.id WHERE s.entry_id=w.id AND m.{column} IN ({placeholders}))"));
    }
    parameters.extend(codes.iter().map(|code| json!(code)));
    Ok(())
}

