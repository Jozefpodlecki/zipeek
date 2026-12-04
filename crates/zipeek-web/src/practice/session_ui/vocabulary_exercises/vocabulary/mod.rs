mod selection;
pub use selection::{VocabularySelection, VocabularySelectionError};
use std::collections::{BTreeSet, HashMap};

use zipeek_core::{Word, WordId};

use crate::practice::PracticeRepository;

pub fn meaning(word: &Word) -> Option<&str> {
    word.english
        .as_deref()
        .and_then(|english| english.split('|').next())
        .map(str::trim)
        .filter(|gloss| !gloss.is_empty())
}

pub fn concise_prompt_meaning(word: &Word) -> Option<&str> {
    meaning(word)
        .and_then(|gloss| gloss.split(';').next())
        .map(str::trim)
        .filter(|gloss| !gloss.is_empty())
}

fn eligible(word: &Word) -> bool {
    !word.simplified.trim().is_empty() && !word.pinyin.trim().is_empty() && meaning(word).is_some()
}

pub fn distinct_eligible_words(words: Vec<Word>, unique_meanings: bool) -> Vec<Word> {
    let mut hanzi = BTreeSet::new();
    let mut meanings = BTreeSet::new();
    words
        .into_iter()
        .filter(eligible)
        .filter(|word| hanzi.insert(word.simplified.trim().to_owned()))
        .filter(|word| {
            !unique_meanings || meanings.insert(meaning(word).unwrap_or_default().to_lowercase())
        })
        .collect()
}

pub fn parse_word_ids(raw: &str) -> Result<BTreeSet<WordId>, String> {
    if raw.len() > 16_384 {
        return Err("Word Set selection is too long".to_owned());
    }
    if raw.is_empty() {
        return Err("The selected Word Set is empty".to_owned());
    }
    let ids = raw
        .split(',')
        .map(|id| {
            let id = id
                .parse::<i64>()
                .map_err(|_| "Invalid Word Set identifier")?;
            WordId::try_from(id).map_err(|_| "Invalid Word Set identifier".to_owned())
        })
        .collect::<Result<BTreeSet<_>, _>>()?;
    if ids.is_empty() {
        return Err("The selected Word Set is empty".to_owned());
    }
    if ids.len() > 1_000 {
        return Err("The selected Word Set exceeds the 1,000-word practice limit".to_owned());
    }
    Ok(ids)
}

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
