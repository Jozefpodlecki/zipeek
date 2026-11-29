use crate::services::database::WordQueryService;
use std::collections::BTreeSet;
use zipeek_core::{Word, WordId};

use super::ranking;

pub(super) async fn load(
    word_queries: &WordQueryService,
    mode: &str,
    ids: &[i32],
    submitted: &str,
) -> Result<Vec<Word>, String> {
    if mode == "sets" {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids = ids
            .iter()
            .copied()
            .map(|id| WordId::try_from(i64::from(id)).map_err(|error| error.to_string()))
            .collect::<Result<BTreeSet<_>, _>>()?;
        word_queries
            .by_ids(&ids)
            .await
            .map_err(|error| error.to_string())
    } else if submitted.trim().is_empty() {
        Ok(Vec::new())
    } else {
        let mut words = word_queries
            .write_hanzi_search(submitted, &ranking::fold_pinyin(submitted), 60)
            .await
            .map_err(|error| error.to_string())?;
        ranking::rank(&mut words, submitted);
        Ok(words)
    }
}
