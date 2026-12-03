use zipeek_core::Word;

use crate::platform::database::queries::{WordLookupError, WordQueryService};

use super::{ranking, state::VocabularyMode};

pub async fn load(
    word_queries: &WordQueryService,
    mode: VocabularyMode,
    ids: &[i32],
    submitted: &str,
) -> Result<Vec<Word>, WordLookupError> {
    match mode {
        VocabularyMode::Sets => word_queries.by_ids(ids.iter().copied()).await,
        VocabularyMode::Search if submitted.trim().is_empty() => Ok(Vec::new()),
        VocabularyMode::Search => {
            let mut words = word_queries
                .write_hanzi_search(submitted, &ranking::fold_pinyin(submitted), 60)
                .await?;
            ranking::rank(&mut words, submitted);
            Ok(words)
        }
    }
}
