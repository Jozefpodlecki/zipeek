mod query;
mod sql;

use serde::Deserialize;
use serde_json::json;
use zipeek_core::{HskLevel, Word};

use crate::platform::database::queries::DbError;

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

impl DictionaryRepository<'_> {
    pub async fn browse_search(&self, request: &BrowseSearch) -> Result<BrowsePage, DbError> {
        #[derive(Deserialize)]
        struct Count {
            count: u32,
        }

        let query = BrowseQuery::new(request)?;
        let count = query.count();
        let counts: Vec<Count> = self.0.query(&count.sql, count.parameters).await?;
        let total = counts.first().map_or(0, |row| row.count);
        let page = query.page();
        let words = self.0.words(&page.sql, page.parameters).await?;
        Ok(BrowsePage { words, total })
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
            .words(sql::ENGLISH_FULL_TEXT, vec![json!(text), json!(limit)])
            .await
    }

    pub async fn write_hanzi_unified_search(
        &self,
        text: &str,
        _folded: &str,
        limit: u32,
    ) -> Result<Vec<Word>, DbError> {
        self.search_words(text, BrowseField::All, limit).await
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
        self.0.words(&page.sql, page.parameters).await
    }
}
