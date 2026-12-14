use std::collections::BTreeSet;
use zipeek_hanzi_writing::is_hanzi_character;
mod query;
use zipeek_db::dictionary::search_sql as sql;

use serde::Deserialize;
use serde_json::json;
use zipeek_core::{Word, WordId};

use crate::dictionary::{LexicalCriteria, PronunciationEligibility};

use crate::dictionary::DbError;

use super::DictionaryRepository;
use query::BrowseQuery;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowseField {
    #[default]
    All,
    Hanzi,
    Pinyin,
    English,
    EnglishFts,
}

impl BrowseField {
    pub const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "All fields"),
        (Self::Hanzi, "Search Hanzi"),
        (Self::Pinyin, "Search Pinyin"),
        (Self::English, "English meanings"),
        (Self::EnglishFts, "English relevance"),
    ];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BrowseEntryType {
    #[default]
    All,
    Word,
    Idiom,
    Proverb,
    OtherExpression,
}

impl BrowseEntryType {
    pub const OPTIONS: [(Self, &'static str); 5] = [
        (Self::All, "All entry types"),
        (Self::Word, "Words"),
        (Self::Idiom, "Idioms"),
        (Self::Proverb, "Proverbs"),
        (Self::OtherExpression, "Other expressions"),
    ];

    pub fn label(self) -> &'static str {
        Self::OPTIONS
            .iter()
            .find(|(value, _)| *value == self)
            .map_or("All entry types", |(_, label)| *label)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BrowseSearch {
    pub text: String,
    pub field: BrowseField,
    pub lexical: LexicalCriteria,
    pub word_set: Option<String>,
    pub saved_word_ids: Option<Vec<i32>>,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DictionaryEntrySummary {
    pub word: Word,
    pub kind: String,
    pub expression_subtype: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BrowsePage {
    pub words: Vec<DictionaryEntrySummary>,
    pub total: u32,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BrowseFilterKind {
    PartOfSpeech,
    Category,
    ExpressionSubtype,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct BrowseFilterMetadata {
    pub kind: BrowseFilterKind,
    pub value: String,
    pub label: String,
}

impl DictionaryRepository<'_> {
    pub async fn english_recording_spellings(
        &self,
        text: &str,
    ) -> Result<BTreeSet<String>, DbError> {
        #[derive(Deserialize)]
        struct Spelling {
            simplified: String,
        }
        let text = text.trim();
        if text.is_empty() || text.chars().count() > 128 {
            return Err(DbError::InvalidRequest(
                "Invalid recording search text".to_owned(),
            ));
        }
        let statement = BrowseQuery::english_recording_spellings(text);
        let rows: Vec<Spelling> = self.0.query(&statement.sql, statement.parameters).await?;
        Ok(rows.into_iter().map(|row| row.simplified).collect())
    }

    pub async fn browse_filter_metadata(&self) -> Result<Vec<BrowseFilterMetadata>, DbError> {
        self.0.query(sql::FILTER_METADATA, Vec::new()).await
    }

    pub async fn random_lexical_word(
        &self,
        criteria: &LexicalCriteria,
        eligibility: Option<PronunciationEligibility>,
        previous: Option<WordId>,
    ) -> Result<Option<Word>, DbError> {
        let statement = BrowseQuery::random(criteria, eligibility, previous)?;
        Ok(self
            .0
            .words(&statement.sql, statement.parameters)
            .await?
            .into_iter()
            .next())
    }

    pub async fn browse_search(&self, request: &BrowseSearch) -> Result<BrowsePage, DbError> {
        #[derive(Deserialize)]
        struct Count {
            count: u32,
        }

        let query = BrowseQuery::new(request)?;
        let count = query.count();
        let counts: Vec<Count> = self.0.query(&count.sql, count.parameters).await?;
        let [count] = counts.as_slice() else {
            return Err(DbError::Decode("Expected one Browse count row".to_owned()));
        };
        let total = count.count;
        let page = query.page();
        let words = self.0.ranked_words(&page.sql, page.parameters).await?;
        Ok(BrowsePage {
            words: self.entry_summaries(words).await?,
            total,
        })
    }

    pub async fn entry_summaries(
        &self,
        words: Vec<Word>,
    ) -> Result<Vec<DictionaryEntrySummary>, DbError> {
        #[derive(Deserialize)]
        struct EntryMetadata {
            id: u32,
            kind: String,
            expression_subtype: Option<String>,
        }
        if words.is_empty() {
            return Ok(Vec::new());
        }
        let placeholders = vec!["?"; words.len()].join(", ");
        let metadata: Vec<EntryMetadata> = self.0.query(
            &format!("SELECT id, kind, expression_subtype FROM lexical_entries WHERE id IN ({placeholders})"),
            words.iter().map(|word| json!(word.id.as_i32())).collect(),
        ).await?;
        let mut summaries = Vec::with_capacity(words.len());
        for word in words {
            let entry = metadata
                .iter()
                .find(|entry| i64::from(entry.id) == i64::from(word.id.as_i32()))
                .ok_or_else(|| DbError::Decode("Missing lexical entry metadata".to_owned()))?;
            summaries.push(DictionaryEntrySummary {
                word,
                kind: entry.kind.clone(),
                expression_subtype: entry.expression_subtype.clone(),
            });
        }
        Ok(summaries)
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
        self.0
            .ranked_words(
                &sql::english_full_text(),
                vec![json!(text), json!(text), json!(limit)],
            )
            .await
    }

    pub async fn write_hanzi_unified_search(
        &self,
        text: &str,
        _folded: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        let field = if !text.trim().is_empty() && text.trim().chars().all(is_hanzi_character) {
            BrowseField::Hanzi
        } else {
            BrowseField::All
        };
        self.search_words(text, field, limit).await
    }

    pub async fn write_hanzi_english_search(
        &self,
        text: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.search_words(text, BrowseField::English, limit).await
    }

    pub(super) async fn search_words(
        &self,
        text: &str,
        field: BrowseField,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        let page = BrowseQuery::new(&BrowseSearch {
            text: text.to_owned(),
            field,
            limit,
            ..Default::default()
        })?
        .page();
        self.0.ranked_words(&page.sql, page.parameters).await
    }
}
