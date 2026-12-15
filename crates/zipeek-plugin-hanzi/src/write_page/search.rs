use zipeek_core::Word;

use zipeek_services::dictionary::{WordLookupError, WordQueryService};

use super::state::VocabularyMode;

pub async fn load(
    word_queries: &WordQueryService,
    mode: VocabularyMode,
    ids: &[i32],
    submitted: &str,
) -> Result<Vec<Word>, WordLookupError> {
    match mode {
        VocabularyMode::Sets => word_queries.by_ids(ids.iter().copied()).await,
        VocabularyMode::Search if submitted.trim().is_empty() => Ok(Vec::new()),
        VocabularyMode::Search => Ok(word_queries.write_hanzi_search(submitted, 60).await?),
    }
}
