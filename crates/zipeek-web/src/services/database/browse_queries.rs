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

#[cfg(test)]
mod tests {
    use super::*;
    use zipeek_core::practice::ParsedPracticeQuery;

    fn request() -> BrowseSearch {
        BrowseSearch {
            text: "火车".to_owned(),
            limit: 20,
            ..Default::default()
        }
    }

    #[test]
    fn default_search_binds_all_text_fields_and_preserves_one_row_per_word() {
        let (sql, params) = browse_query(&request()).unwrap();
        assert_eq!(sql.matches('?').count(), params.len());
        assert!(sql.contains("word_search_keys"));
        assert!(sql.contains("match_bm25"));
        assert!(sql.contains("EXISTS"));
        assert!(sql.ends_with("w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?"));
    }

    #[test]
    fn combined_filters_are_and_across_dimensions_or_within_each_dimension() {
        let level = ParsedPracticeQuery::from_pairs([("hsk", "3.0"), ("level", "2")])
            .filter
            .level;
        let mut request = request();
        request.field = BrowseField::Hanzi;
        request.hsk = Some(level);
        request.part_of_speech = vec!["verb".into(), "noun".into()];
        request.categories = vec!["travel".into(), "transport".into()];
        request.offset = 40;
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.contains("CASE ? WHEN 'hsk2' THEN w.hsk2_level WHEN 'hsk3' THEN w.hsk3_level END = ?"));
        assert!(sql.contains("JOIN lexical_sense_pos"));
        assert!(sql.contains("JOIN lexical_sense_categories m"));
        assert!(sql.contains("category_ancestry WHERE ancestor_slug IN"));
        assert!(!sql.contains("火车"));
        assert_eq!(
            params,
            vec![
                json!("火车"),
                json!("火车"),
                json!("hsk3"),
                json!(2),
                json!("verb"),
                json!("noun"),
                json!("travel"),
                json!("transport"),
                json!("火车"), json!("火车"), json!("火车"), json!("火车"),
                json!(20),
                json!(40)
            ]
        );
    }

    #[test]
    fn rejects_unbounded_pages_and_invalid_codes() {
        let mut request = request();
        request.limit = 101;
        assert!(browse_query(&request).is_err());
        request.limit = 20;
        request.categories = vec!["travel'); DROP TABLE lexical_entries; --".into()];
        assert!(browse_query(&request).is_err());
        request.categories.clear();
        request.text = "x".repeat(129);
        assert!(browse_query(&request).is_err());
    }

    #[test]
    fn empty_text_and_field_scoping_are_supported() {
        let mut request = request();
        request.text = " ".into();
        let (sql, params) = browse_query(&request).unwrap();
        assert!(!sql.contains("word_senses"));
        assert_eq!(params, vec![json!(20), json!(0)]);
        request.text = "train".into();
        request.field = BrowseField::English;
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.contains("lexical_senses"));
        assert!(!sql.contains("w.pinyin"));
        assert_eq!(params, vec![json!("train"), json!("train"), json!("train"), json!("train"), json!(20), json!(0)]);
    }
    #[test]
    fn fts_browse_uses_bm25_and_preserves_filters_and_pagination() {
        let mut request = request();
        request.text = "beautiful house".to_owned();
        request.field = BrowseField::EnglishFts;
        request.hsk = HskLevel::try_from((HskSystem::Hsk3, 2)).ok();
        request.offset = 10;
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.contains("fts_main_word_search_documents.match_bm25(word_id, ?)"));
        assert!(sql.contains("relevance.score IS NOT NULL"));
        assert!(sql.contains("ORDER BY relevance.score DESC"));
        assert!(sql.contains("CASE ? WHEN 'hsk2' THEN w.hsk2_level WHEN 'hsk3' THEN w.hsk3_level END = ?"));
        assert_eq!(params.first(), Some(&json!("beautiful house")));
        assert_eq!(params[params.len() - 2..], [json!(20), json!(10)]);
    }

    #[test]
    fn predefined_set_uses_bindings_and_rejects_unknown_ids() {
        let mut request = request();
        request.word_set = Some("travel".to_owned());
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.contains("w.simplified IN (?,?,?,?,?,?,?)"));
        assert!(params.contains(&json!("机场")));
        assert!(!sql.contains("机场"));
        request.word_set = Some("unknown".to_owned());
        assert!(browse_query(&request).is_err());
    }

    #[test]
    fn saved_word_set_binds_ids_and_rejects_invalid_entries() {
        let mut request = request();
        request.saved_word_ids = Some(vec![4, 9]);
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.contains("w.id IN (?,?)"));
        assert!(params.contains(&json!(4)));
        assert!(params.contains(&json!(9)));
        request.saved_word_ids = Some(Vec::new());
        assert!(browse_query(&request).unwrap().0.contains("AND FALSE"));
        request.saved_word_ids = Some(vec![0]);
        assert!(browse_query(&request).is_err());
    }

    #[test]
    fn pagination_fetches_exact_page_size() {
        let mut request = request();
        request.limit = 100;
        request.offset = 200;
        let (sql, params) = browse_query(&request).unwrap();
        assert!(sql.ends_with("ORDER BY w.frequency_rank ASC NULLS LAST, w.id ASC LIMIT ? OFFSET ?"));
        assert_eq!(&params[params.len() - 2..], &[json!(100), json!(200)]);
    }

    #[test]
    fn count_uses_identical_filters_without_order_or_page_bindings() {
        let mut request = request();
        request.field = BrowseField::English;
        request.categories = vec!["travel".to_owned()];
        request.offset = 200;
        let (filters, count_params) = browse_filter(&request).unwrap();
        let (page, page_params) = browse_query(&request).unwrap();
        assert!(filters.starts_with("FROM lexical_entries AS w"));
        assert!(!filters.contains("ORDER BY"));
        assert!(page.contains(&filters));
        assert_eq!(count_params, page_params[..page_params.len() - 4]);
    }

    #[test]
    fn category_membership_has_word_id_and_no_join_multiplication() {
        let mut request = request();
        request.categories = vec!["travel".to_owned()];
        let (sql, _) = browse_query(&request).unwrap();
        assert!(sql.contains(
            "JOIN lexical_sense_categories m ON m.sense_id=s.id"
        ));
    }
}
