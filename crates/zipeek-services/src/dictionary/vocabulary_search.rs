use std::collections::BTreeMap;

use thiserror::Error;
use zipeek_application::dictionary::{MistakeSearchOrder, SearchQueryError, VocabularySearchQuery};
use zipeek_browser::time::utc_now_ms;
use zipeek_core::{Word, WordId};
use zipeek_db::learning::queries::MISTAKE_VOCABULARY_PAGE_SIZE;
use zipeek_hanzi_writing::hanzi_characters;

use super::{LoadedWordSearch, WordQueryService};
use crate::{learning::LearningHistoryRepository, preferences::PreferencesStore};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VocabularySearchCursor {
    query: VocabularySearchQuery,
    start_ms: i64,
    end_ms: i64,
    after: (i64, String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct VocabularySearchPage {
    pub words: Vec<Word>,
    pub next: Option<VocabularySearchCursor>,
}

impl VocabularySearchPage {
    pub fn from_words(words: Vec<Word>) -> Self {
        Self { words, next: None }
    }
}

#[derive(Debug, Error)]
pub enum VocabularySearchError {
    #[error(transparent)]
    Query(#[from] SearchQueryError),
    #[error("Enable Practice history saving in Settings to search saved mistakes.")]
    HistoryDisabled,
    #[error("Preferences are unavailable: {0}")]
    Preferences(String),
    #[error("Saved Practice history is unavailable: {0}")]
    History(String),
    #[error("Dictionary search is unavailable: {0}")]
    Dictionary(String),
    #[error("This search page belongs to another query. Search again.")]
    Cursor,
    #[error("The current time is unavailable. Try the search again.")]
    Clock,
}

pub struct VocabularySearchService {
    words: WordQueryService,
    history: LearningHistoryRepository,
    preferences: PreferencesStore,
}

impl VocabularySearchService {
    pub fn new(
        words: WordQueryService,
        history: LearningHistoryRepository,
        preferences: PreferencesStore,
    ) -> Self {
        Self {
            words,
            history,
            preferences,
        }
    }

    fn require_history(&self) -> Result<(), VocabularySearchError> {
        if !self
            .preferences
            .read_checked()
            .map_err(|error| VocabularySearchError::Preferences(error.to_string()))?
            .learning_history_enabled
        {
            return Err(VocabularySearchError::HistoryDisabled);
        }
        Ok(())
    }

    pub async fn search(
        &self,
        input: &str,
        cursor: Option<&VocabularySearchCursor>,
    ) -> Result<VocabularySearchPage, VocabularySearchError> {
        let query = VocabularySearchQuery::parse(input)?;
        if !query.mistakes {
            if cursor.is_some() {
                return Err(VocabularySearchError::Cursor);
            }
            let words = self
                .words
                .write_hanzi_search(&query.text, 60)
                .await
                .map_err(|error| VocabularySearchError::Dictionary(error.to_string()))?;
            return Ok(VocabularySearchPage::from_words(words));
        }
        self.require_history()?;
        if cursor.is_some_and(|cursor| cursor.query != query) {
            return Err(VocabularySearchError::Cursor);
        }
        let end_ms = match cursor {
            Some(cursor) => cursor.end_ms,
            None => utc_now_ms().ok_or(VocabularySearchError::Clock)?,
        };
        let start_ms = cursor.map_or_else(|| query.start_ms(end_ms), |cursor| cursor.start_ms);
        let mut rows = self
            .history
            .mistake_vocabulary_page(
                query.order == MistakeSearchOrder::Newest,
                query.exercise.map(|exercise| exercise.as_str().to_owned()),
                start_ms,
                end_ms,
                cursor.map(|cursor| cursor.after.clone()),
            )
            .await
            .map_err(|error| VocabularySearchError::History(error.to_string()))?;
        self.require_history()?;
        if rows.len() > MISTAKE_VOCABULARY_PAGE_SIZE + 1 {
            return Err(VocabularySearchError::History(
                "Invalid history page length".into(),
            ));
        }
        let more = rows.len() > MISTAKE_VOCABULARY_PAGE_SIZE;
        rows.truncate(MISTAKE_VOCABULARY_PAGE_SIZE);
        let mut ids = Vec::new();
        let mut times = Vec::new();
        for row in &rows {
            let id = row
                .word_id
                .parse::<i64>()
                .ok()
                .and_then(|value| WordId::try_from(value).ok())
                .filter(|id| id.as_i32().to_string() == row.word_id)
                .ok_or_else(|| {
                    VocabularySearchError::History("Invalid saved vocabulary identity".into())
                })?;
            let time = row
                .last_mistake_ms
                .parse::<i64>()
                .ok()
                .filter(|time| (start_ms..=end_ms).contains(time))
                .ok_or_else(|| {
                    VocabularySearchError::History("Invalid saved mistake time".into())
                })?;
            ids.push(id.as_i32());
            times.push(time);
        }
        let next = if more {
            rows.last()
                .zip(times.last())
                .map(|(row, &time)| VocabularySearchCursor {
                    query: query.clone(),
                    start_ms,
                    end_ms,
                    after: (time, row.word_id.clone()),
                })
        } else {
            None
        };
        let words = self
            .words
            .by_ids(ids.iter().copied())
            .await
            .map_err(|error| VocabularySearchError::Dictionary(error.to_string()))?;
        self.require_history()?;
        let mut by_id: BTreeMap<_, _> = words
            .into_iter()
            .map(|word| (word.id.as_i32(), word))
            .collect();
        let text = LoadedWordSearch::new(&query.text);
        let words = ids
            .into_iter()
            .filter_map(|id| by_id.remove(&id))
            .filter(|word| {
                !hanzi_characters(&word.simplified).is_empty()
                    && (query.text.is_empty() || text.matches(word))
            })
            .collect();
        Ok(VocabularySearchPage { words, next })
    }
}
