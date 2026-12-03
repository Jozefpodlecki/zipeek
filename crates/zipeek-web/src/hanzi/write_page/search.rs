use crate::platform::database::queries::WordLookupError;
use crate::platform::database::queries::WordQueryService;
use zipeek_core::Word;

use super::{ranking, state::VocabularyMode};

pub(super) async fn load(
    word_queries: &WordQueryService,
    mode: VocabularyMode,
    ids: &[i32],
    submitted: &str,
) -> Result<Vec<Word>, WordLookupError> {
    match mode {
        VocabularyMode::Sets if ids.is_empty() => Ok(Vec::new()),
        VocabularyMode::Sets => word_queries.by_raw_ids(ids).await,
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
