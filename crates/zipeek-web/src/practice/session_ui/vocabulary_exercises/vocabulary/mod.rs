mod selection;
pub use selection::{VocabularySelection, VocabularySelectionError};
use std::collections::HashMap;

use zipeek_core::Word;

use crate::practice::PracticeRepository;

pub async fn load_words(
    word_queries: &PracticeRepository,
    query: &HashMap<String, String>,
    unique_meanings: bool,
) -> Result<Vec<Word>, String> {
    VocabularySelection::from_query(query)
        .map_err(|error| error.to_string())?
        .load(word_queries, unique_meanings)
        .await
        .map_err(|error| error.to_string())
}
