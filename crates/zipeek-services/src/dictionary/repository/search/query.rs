use serde_json::{Value, json};
use zipeek_ai_protocol::starter_set;
use zipeek_application::dictionary::*;
use zipeek_core::*;

use crate::dictionary::*;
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
        Self::search(&mut query, BrowseField::ENGLISH, text);
        query.select("DISTINCT w.simplified")
    }

    pub fn count(&self) -> SqlStatement {
        self.0.count()
    }

    pub fn page(&self) -> SqlStatement {
        self.0.select("w.id")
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
        match field {
            BrowseField::All
            | BrowseField::Meaning {
                language: MeaningSearchLanguage::English,
                ..
            } => {
                let include_glosses = field != BrowseField::ENGLISH_FTS;
                let include_written_forms = field == BrowseField::All;
                let mut parameters = vec![json!(text), json!(text)];
                if include_glosses {
                    parameters.push(json!(text));
                }
                if include_written_forms {
                    parameters.push(json!(text));
                    parameters.extend(Self::pinyin_parameters(text));
                }
                query.join(SqlFragment::new(
                    sql::candidate_join(include_glosses, include_written_forms),
                    parameters,
                ));
            }
            BrowseField::WrittenForm => {
                query.join(SqlFragment::new(sql::written_join(), [json!(text)]))
            }
            BrowseField::Transcription(TranscriptionSystem::Pinyin) => query.join(
                SqlFragment::new(sql::pinyin_join(), Self::pinyin_parameters(text)),
            ),
        }
    }

    fn pinyin_parameters(text: &str) -> [Value; 3] {
        let Some(search) = PinyinSearch::parse(text) else {
            return [json!(""), json!(""), json!("")];
        };
        [
            json!(search.compact().unwrap_or_default()),
            json!(search.sequence_pattern()),
            json!(search.completion_pattern()),
        ]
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
                BrowseField::Meaning {
                    language: MeaningSearchLanguage::English,
                    mode: MeaningSearchMode::FullText,
                } => query.order_by(SqlFragment::new("relevance.score DESC", [])),
                BrowseField::Meaning {
                    language: MeaningSearchLanguage::English,
                    mode: MeaningSearchMode::GlossesAndFullText,
                } => {
                    query.order_by(SqlFragment::new(
                        "relevance.meaning_rank ASC NULLS LAST",
                        [],
                    ));
                    query.order_by(SqlFragment::new("relevance.score DESC NULLS LAST", []));
                }
                BrowseField::All => {
                    query.order_by(SqlFragment::new(sql::UNIFIED_RANK, []));
                    query.order_by(SqlFragment::new(sql::UNIFIED_SEMANTIC_SCORE, []));
                }
                BrowseField::WrittenForm => {
                    query.order_by(SqlFragment::new("relevance.written_rank ASC", []));
                }
                BrowseField::Transcription(TranscriptionSystem::Pinyin) => {
                    query.order_by(SqlFragment::new("relevance.pronunciation_rank ASC", []));
                }
            }
            query.order_by(SqlFragment::new("w.frequency_rank ASC NULLS LAST", []));
        }
        if text.is_empty() {
            query.order_by(SqlFragment::new(sql::DEFAULT_HEADWORD_RANK, []));
        }
        query.order_by(LexicalEntries::BROWSE_ID.asc());
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn browse_search_binds_each_candidate_branch_in_sql_order() {
        let text = "to speak";
        for (field, expected_count, expected_page) in [
            (BrowseField::All, 7, 9),
            (BrowseField::ENGLISH, 3, 5),
            (BrowseField::ENGLISH_FTS, 2, 4),
            (BrowseField::WrittenForm, 1, 3),
            (BrowseField::PINYIN, 3, 5),
        ] {
            let query = BrowseQuery::new(&BrowseSearch {
                text: text.to_owned(),
                field,
                limit: 60,
                offset: 10,
                ..Default::default()
            })
            .unwrap();
            let count = query.count();
            let page = query.page();
            assert_eq!(count.parameters.len(), expected_count);
            assert_eq!(page.parameters.len(), expected_page);
            assert_eq!(count.sql.matches('?').count(), expected_count);
            assert_eq!(page.sql.matches('?').count(), expected_page);
            assert_eq!(
                &page.parameters[..expected_count],
                count.parameters.as_slice()
            );
            assert_eq!(
                &page.parameters[expected_page - 2..],
                &[json!(60), json!(10)]
            );
            if field == BrowseField::All {
                assert_eq!(
                    count.parameters,
                    vec![
                        json!(text),
                        json!(text),
                        json!(text),
                        json!(text),
                        json!(""),
                        json!("to[0-5]? speak[0-5]?"),
                        json!("to[0-5]? speak[a-z]+[0-5]?"),
                    ]
                );
                assert!(count.sql.contains("GROUP BY id"));
                assert!(!count.sql.contains("CROSS JOIN (SELECT"));
            }
        }
    }
}
