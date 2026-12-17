use std::collections::BTreeSet;
use zipeek_core::Word;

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
        .filter(|word| {
            let written = word.simplified.trim();
            let gloss = meaning(word).unwrap_or_default().to_lowercase();
            if hanzi.contains(written) || (unique_meanings && meanings.contains(&gloss)) {
                return false;
            }
            hanzi.insert(written.to_owned());
            if unique_meanings {
                meanings.insert(gloss);
            }
            true
        })
        .collect()
}
