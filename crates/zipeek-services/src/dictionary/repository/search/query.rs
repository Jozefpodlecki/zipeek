use serde_json::json;
use zipeek_ai_protocol::starter_set;
use zipeek_core::{HskSystem, WordId, normalize_for_comparison};

use crate::dictionary::{LexicalCriteria, PronunciationEligibility};
use zipeek_db::{SelectQuery, SqlFragment, SqlStatement, dictionary::LexicalEntries};

use crate::dictionary::DbError;

use super::{BrowseEntryType, BrowseField, BrowseSearch, sql};

pub struct BrowseQuery(SelectQuery);

impl BrowseQuery {
    pub fn new(request: &BrowseSearch) -> Result<Self, DbError> {
        Self::validate(request)?;
        let text = request.text.trim();
        let mut query = SelectQuery::from_table(LexicalEntries::BROWSE);
        if !text.is_empty() {
            Self::search(&mut query, request.field, text);
        }
        Self::lexical(&mut query, &request.lexical)?;
        Self::collections(&mut query, request)?;
        Self::order(&mut query, request.field, text);
        query.paginate(request.limit, request.offset);
        Ok(Self(query))
    }

    pub fn english_recording_spellings(text: &str) -> SqlStatement {
        let mut query = SelectQuery::from_table(LexicalEntries::BROWSE);
        Self::search(&mut query, BrowseField::English, text);
        query.select("DISTINCT w.simplified")
    }

    pub fn count(&self) -> SqlStatement {
        self.0.count()
    }

    pub fn page(&self) -> SqlStatement {
        self.0.select("w.*")
    }

    pub fn random(
        criteria: &LexicalCriteria,
        eligibility: Option<PronunciationEligibility>,
        previous: Option<WordId>,
    ) -> Result<SqlStatement, DbError> {
        let mut query = SelectQuery::from_table(LexicalEntries::BROWSE);
        Self::lexical(&mut query, criteria)?;
        if let Some(eligibility) = eligibility {
            query.filter(SqlFragment::new(sql::PRONUNCIATION_ELIGIBLE, []));
            if !eligibility.include_single_character {
                query.filter(SqlFragment::new("w.character_count > 1", []));
            }
            if !eligibility.include_classifier_only {
                query.filter(SqlFragment::new(sql::NOT_CLASSIFIER_ONLY, []));
            }
        }
        if let Some(previous) = previous {
            query.order_by(SqlFragment::new(
                "CASE WHEN w.id = ? THEN 1 ELSE 0 END",
                [json!(previous.as_i32())],
            ));
        }
        query.order_by(SqlFragment::new("random()", []));
        query.limit(1);
        Ok(query.select("w.*"))
    }

    fn lexical(query: &mut SelectQuery, criteria: &LexicalCriteria) -> Result<(), DbError> {
        for codes in [&criteria.part_of_speech, &criteria.categories] {
            if codes.len() > 64
                || codes.iter().any(|code| {
                    code.is_empty()
                        || code.len() > 64
                        || !code
                            .bytes()
                            .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
                })
            {
                return Err(DbError::InvalidRequest(
                    "Invalid lexical filter code".to_owned(),
                ));
            }
        }
        if let Some(level) = criteria.hsk {
            let system = match level.system() {
                HskSystem::Hsk2 => "w.hsk2_level = ?",
                HskSystem::Hsk3 => "w.hsk3_level = ?",
            };
            query.filter(SqlFragment::new(system, [json!(level.as_i32())]));
        }
        Self::entry_type(query, criteria.entry_type);
        if let Some(subtype) = &criteria.expression_subtype {
            query.filter(SqlFragment::new(
                "w.expression_subtype = ?",
                [json!(subtype)],
            ));
        }
        if !criteria.part_of_speech.is_empty() || !criteria.categories.is_empty() {
            let mut predicates = Vec::new();
            let mut parameters = Vec::new();
            if !criteria.part_of_speech.is_empty() {
                let placeholders = vec!["?"; criteria.part_of_speech.len()].join(", ");
                predicates.push(format!(
                    "EXISTS (SELECT 1 FROM lexical_sense_pos AS p WHERE p.sense_id = s.id AND p.code IN ({placeholders}))"
                ));
                parameters.extend(criteria.part_of_speech.iter().map(|code| json!(code)));
            }
            if !criteria.categories.is_empty() {
                let placeholders = vec!["?"; criteria.categories.len()].join(", ");
                predicates.push(format!(
                    "EXISTS (SELECT 1 FROM lexical_sense_categories AS m JOIN categories AS c ON c.id = m.category_id JOIN category_ancestry AS a ON a.descendant_slug = c.slug WHERE m.sense_id = s.id AND a.ancestor_slug IN ({placeholders}))"
                ));
                parameters.extend(criteria.categories.iter().map(|code| json!(code)));
            }
            query.filter(SqlFragment::new(
                format!(
                    "EXISTS (SELECT 1 FROM lexical_senses AS s WHERE s.entry_id = w.id AND {})",
                    predicates.join(" AND ")
                ),
                parameters,
            ));
        }
        Ok(())
    }

    fn validate(request: &BrowseSearch) -> Result<(), DbError> {
        if request.limit == 0 || request.limit > 100 {
            return Err(DbError::InvalidRequest(
                "Browse page size must be between 1 and 100".to_owned(),
            ));
        }
        if request.text.trim().chars().count() > 128 {
            return Err(DbError::InvalidRequest(
                "Browse search is limited to 128 characters".to_owned(),
            ));
        }
        if let Some(ids) = &request.saved_word_ids {
            if ids.len() > 1000 || ids.iter().any(|id| *id <= 0) {
                return Err(DbError::InvalidRequest(
                    "Invalid saved Word Set IDs".to_owned(),
                ));
            }
        }
        Ok(())
    }

    fn search(query: &mut SelectQuery, field: BrowseField, text: &str) {
        if matches!(
            field,
            BrowseField::All | BrowseField::English | BrowseField::EnglishFts
        ) {
            query.join(SqlFragment::new(sql::RELEVANCE, [json!(text)]));
        }
        match field {
            BrowseField::All => query.filter(SqlFragment::any([
                Self::hanzi(text),
                Self::pinyin(text),
                Self::english(text),
            ])),
            BrowseField::Hanzi => query.filter(Self::hanzi(text)),
            BrowseField::Pinyin => query.filter(Self::pinyin(text)),
            BrowseField::English => query.filter(Self::english(text)),
            BrowseField::EnglishFts => {
                query.filter(SqlFragment::new("relevance.score IS NOT NULL", []))
            }
        }
    }

    fn hanzi(text: &str) -> SqlFragment {
        SqlFragment::new(sql::HANZI, [json!(text), json!(text)])
    }

    fn pinyin(text: &str) -> SqlFragment {
        let numeric: String = if text.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)) {
            String::new()
        } else {
            normalize_for_comparison(text)
                .chars()
                .filter(|c| c.is_ascii_alphanumeric())
                .collect()
        };
        let plain: String = numeric
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .collect();
        SqlFragment::new(
            sql::PINYIN,
            [json!(plain), json!(plain), json!(numeric), json!(numeric)],
        )
    }

    fn english(text: &str) -> SqlFragment {
        SqlFragment::new(sql::ENGLISH, [json!(text)])
    }

    fn entry_type(query: &mut SelectQuery, entry_type: BrowseEntryType) {
        let (column, value) = match entry_type {
            BrowseEntryType::All => return,
            BrowseEntryType::Word => ("w.kind = ?", "word"),
            BrowseEntryType::Idiom => ("w.kind = ?", "idiom"),
            BrowseEntryType::Proverb => ("w.kind = ?", "proverb"),
            BrowseEntryType::OtherExpression => {
                query.filter(SqlFragment::new(
                    "w.kind IN ('saying', 'fixed_phrase', 'interjection_expression')",
                    [],
                ));
                return;
            }
        };
        query.filter(SqlFragment::new(column, [json!(value)]));
    }

    fn collections(query: &mut SelectQuery, request: &BrowseSearch) -> Result<(), DbError> {
        if let Some(ids) = &request.saved_word_ids {
            query.filter(LexicalEntries::BROWSE_ID.in_values(ids.iter().map(|id| json!(id))));
        }
        if let Some(id) = request.word_set.as_deref() {
            let set = starter_set(id)
                .ok_or_else(|| DbError::InvalidRequest("Unknown predefined Word Set".to_owned()))?;
            query.filter(
                LexicalEntries::BROWSE_SIMPLIFIED
                    .in_values(set.vocabulary.iter().map(|word| json!(word))),
            );
        }
        Ok(())
    }

    fn order(query: &mut SelectQuery, field: BrowseField, text: &str) {
        if !text.is_empty() {
            match field {
                BrowseField::EnglishFts => {
                    query.order_by(SqlFragment::new("relevance.score DESC", []))
                }
                BrowseField::English => {
                    query.order_by(SqlFragment::new(
                        sql::ENGLISH_RANK,
                        [json!(text), json!(text)],
                    ));
                    query.order_by(SqlFragment::new("relevance.score DESC NULLS LAST", []));
                }
                BrowseField::All | BrowseField::Hanzi => {
                    query.order_by(SqlFragment::new(
                        sql::HANZI_RANK,
                        (0..4).map(|_| json!(text)),
                    ));
                    if field == BrowseField::All {
                        query.order_by(SqlFragment::new("relevance.score DESC NULLS LAST", []));
                    }
                }
                BrowseField::Pinyin => {}
            }
            query.order_by(SqlFragment::new("w.frequency_rank ASC NULLS LAST", []));
        }
        if text.is_empty() {
            query.order_by(SqlFragment::new(sql::DEFAULT_HEADWORD_RANK, []));
        }
        query.order_by(LexicalEntries::BROWSE_ID.asc());
    }
}
