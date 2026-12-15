use zipeek_services::practice::PracticeRepository;
use zipeek_core::Word;
use std::collections::BTreeSet;
use zipeek_exercises::practice_draft::VocabularyCombination;
use zipeek_exercises::character_hunt::Candidate;

use super::super::config::VocabularySource;
use crate::dictionary::{WordLookupError, WordQueryService};
use crate::practice::decode_vocabulary_filter;
use zipeek_services::dictionary::DbError;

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
        VocabularySource::Invalid(message) => return Err(VocabularyError::Filter(message.clone())),
        VocabularySource::Composed(source) => {
            let (filters, ids, combination) = source.composition().ok_or_else(|| VocabularyError::Filter("Invalid composed vocabulary".into()))?;
            let ids = ids.iter().copied().collect::<BTreeSet<_>>();
            match combination {
                VocabularyCombination::Union => {
                    let mut explicit = words.by_ids(ids.iter().map(|id| id.as_i32())).await?;
                    let mut seen = explicit.iter().map(|word| word.id).collect::<BTreeSet<_>>();
                    explicit.extend(practice.character_hunt_words_for_filters(filters).await?.into_iter().filter(|word| seen.insert(word.id)));
                    explicit.sort_by_key(|word| word.id);
                    explicit
                }
                VocabularyCombination::FilterCollections => practice.practice_eligible_words_in_filtered_set(filters, &ids).await?,
            }
        }
        VocabularySource::WordSet(ids) => words.by_ids(ids.iter().copied()).await?,
        VocabularySource::Hsk { standard, level } => {
            words.game_words_for_hsk(*standard, *level).await?
        }
        VocabularySource::Filters(encoded) => {
            let filters = decode_vocabulary_filter(encoded).map_err(VocabularyError::Filter)?;
            practice.character_hunt_words_for_filters(&filters).await?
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
