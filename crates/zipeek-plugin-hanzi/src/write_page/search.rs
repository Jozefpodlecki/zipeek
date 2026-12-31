use zipeek_services::{learning::LearningHistoryRepository, preferences::PreferencesStore};

use zipeek_services::dictionary::*;

use super::state::VocabularyMode;

pub async fn load(
    word_queries: &WordQueryService,
    mode: VocabularyMode,
    ids: &[i32],
    submitted: &str,
    history: &LearningHistoryRepository,
    preferences: &PreferencesStore,
    cursor: Option<&VocabularySearchCursor>,
) -> Result<VocabularySearchPage, String> {
    match mode {
        VocabularyMode::Sets => word_queries
            .by_ids(ids.iter().copied())
            .await
            .map(VocabularySearchPage::from_words)
            .map_err(|error| error.to_string()),
        VocabularyMode::Search if submitted.trim().is_empty() => {
            Ok(VocabularySearchPage::from_words(Vec::new()))
        }
        VocabularyMode::Search => {
            VocabularySearchService::new(word_queries.clone(), history.clone(), preferences.clone())
                .search(submitted, cursor)
                .await
                .map_err(|error| error.to_string())
        }
    }
}
