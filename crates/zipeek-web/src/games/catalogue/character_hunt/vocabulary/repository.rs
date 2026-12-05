use crate::practice::PracticeRepository;
use zipeek_core::Word;
use zipeek_exercises::character_hunt::Candidate;

use super::super::config::VocabularySource;
use crate::dictionary::{WordQueryService, WordLookupError};
use crate::platform::database::queries::DbError;
use crate::practice::decode_vocabulary_filter;

#[derive(Debug, thiserror::Error)]
pub enum VocabularyError {
    #[error(transparent)]
    Lookup(#[from] WordLookupError),
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("Invalid vocabulary filter: {0}")]
    Filter(String),
}

pub async fn load_candidates(
    words: &WordQueryService,
    practice: &PracticeRepository,
    source: &VocabularySource,
) -> Result<Vec<Candidate>, VocabularyError> {
    let words = match source {
        VocabularySource::WordSet(ids) => words
            .by_ids(ids.iter().copied())
            .await?,
        VocabularySource::Hsk { standard, level } => words
            .game_words_for_hsk(*standard, *level)
            .await?,
        VocabularySource::Filters(encoded) => {
            let filters = decode_vocabulary_filter(encoded).map_err(VocabularyError::Filter)?;
            practice
                .character_hunt_words_for_filters(&filters)
                .await?
        }
    };
    Ok(words.into_iter().filter_map(candidate).collect())
}

fn candidate(word: Word) -> Option<Candidate> {
    let hanzi = word.simplified.trim();
    let count = hanzi.chars().count();
    if !(2..=3).contains(&count) {
        return None;
    }

    let syllables: Vec<String> = word.pinyin.split_whitespace().map(str::to_owned).collect();
    let readings = (syllables.len() == count).then_some(syllables);
    let meaning = word
        .english
        .as_deref()
        .and_then(|glosses| glosses.split('|').next())
        .map(str::trim)
        .filter(|gloss| !gloss.is_empty())
        .map(str::to_owned);
    let candidate = Candidate {
        hanzi: hanzi.to_owned(),
        readings,
        meaning,
    };
    candidate.is_eligible().then_some(candidate)
}
