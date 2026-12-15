use zipeek_services::practice::PracticeRepository;
use crate::dictionary::DictionaryRepository;
use zipeek_application::practice::decode_vocabulary_filter as decode;

use std::iter::once;

use zipeek_core::round::CandidatePool;

use std::collections::BTreeMap;
use thiserror::Error;
use zipeek_core::{
    HskLevel, Word, WordId,
    practice::{
        ExerciseVariant, NormalizedPracticeQuery, ParsedPracticeQuery, PracticeFilter,
        PracticeMode, SeedDisposition,
    },
    round::{BuildError, ContextPool, Round, RoundCandidates, RoundContent, build_round},
};
use zipeek_services::dictionary::Database;
use zipeek_services::dictionary::DbError;

#[derive(Debug, Error)]
pub enum PracticeLoadError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Build(#[from] BuildError),
    #[error("Invalid Word Set snapshot: {0}")]
    WordSet(String),
    #[error("Invalid dictionary vocabulary filter: {0}")]
    Filter(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedPractice {
    pub query: NormalizedPracticeQuery,
    pub round: Round,
    pub words: BTreeMap<WordId, Word>,
    pub next_pool_size: u64,
}

pub async fn prepare_practice(
    database: &Database,
    variant: ExerciseVariant,
    parsed: &ParsedPracticeQuery,
) -> Result<PreparedPractice, PracticeLoadError> {
    if parsed
        .warnings
        .iter()
        .any(|warning| warning.field == "set_ids")
    {
        return Err(PracticeLoadError::WordSet(
            "The shared Word Set URL is invalid. Return to Practice Setup and choose a set again."
                .to_owned(),
        ));
    }
    if parsed
        .warnings
        .iter()
        .any(|warning| warning.field == "source")
    {
        return Err(PracticeLoadError::Filter(
            "Invalid or incompatible filtered practice source".to_owned(),
        ));
    }
    let filters = parsed
        .dictionary_source
        .as_deref()
        .map(decode)
        .transpose()
        .map_err(PracticeLoadError::Filter)?;
    let mut ids = parsed.exclusions.clone();
    if !matches!(parsed.mode, PracticeMode::Fixed(_))
        && let Some(id) = parsed.seed
    {
        ids.insert(id);
    }
    let dictionary = DictionaryRepository::new(database);
    let repository = PracticeRepository::new(database);
    let rows = dictionary.words_by_ids(&ids).await?;
    let rows = rows
        .iter()
        .map(|word| (word.id, word))
        .collect::<BTreeMap<_, _>>();
    let query = parsed.normalize(variant, |id| rows.get(&id).copied());
    let original_seed = query
        .seed
        .original_id()
        .and_then(|id| rows.get(&id).copied());
    let initial_filter = match query.seed {
        SeedDisposition::Ready(id) => original_seed
            .and_then(seed_context)
            .ok_or(BuildError::InvalidSeed { id })?,
        _ => query.filter.clone(),
    };
    let filtered_words = if let Some(filters) = &filters {
        Some(
            repository
                .practice_exact_pool_for_filters(filters, &query.exclusions)
                .await?,
        )
    } else {
        None
    };
    let initial = if let Some(words) = filtered_words {
        CandidatePool {
            strict: words.clone(),
            hsk_widened: words.clone(),
            hsk_widened_any_pos: words,
        }
    } else if let Some(ids) = &query.word_set {
        repository
            .candidate_pool_for_set(ids, &query.exclusions)
            .await?
    } else {
        repository
            .candidate_pool(&initial_filter, &query.exclusions)
            .await?
    };
    let mut recovery = Vec::new();
    let mut recovered_views = Vec::new();
    if matches!(query.seed, SeedDisposition::RecoveryRequired(_)) {
        recovery = repository.hsk_union(&query.exclusions).await?;
        let mut contexts = BTreeMap::new();
        for word in &recovery {
            if let Some(filter) = seed_context(word) {
                contexts
                    .entry((
                        filter.level.system() as u8,
                        filter.level.as_i32(),
                        filter.pos_tokens(),
                    ))
                    .or_insert(filter);
            }
        }
        for filter in contexts.into_values() {
            let pool = repository
                .candidate_pool(&filter, &query.exclusions)
                .await?;
            recovered_views.push(ContextPool { filter, pool });
        }
    }
    let mut build_query = query.clone();
    if filters.is_some() {
        build_query.word_set = Some(initial.strict.iter().map(|word| word.id).collect());
    }
    let round = build_round(
        RoundCandidates {
            initial: &initial,
            original_seed,
            recovery: &recovery,
            recovered_views: &recovered_views,
        },
        variant,
        &build_query,
    )?;
    let cards = match &round.content {
        RoundContent::Mcq {
            prompt, options, ..
        } => once(prompt).chain(options).collect::<Vec<_>>(),
        RoundContent::Matching { left, right } => left.iter().chain(right).collect(),
    };
    let ids = cards.iter().map(|card| card.word_id).collect();
    let words = repository
        .practice_eligible_words_by_ids(&ids)
        .await?
        .into_iter()
        .map(|word| (word.id, word))
        .collect::<BTreeMap<_, _>>();
    if words.len() != ids.len() {
        return Err(
            DbError::Decode("Practice display words missing from dictionary".to_owned()).into(),
        );
    }
    let next_pool_size = if filters.is_some() || query.word_set.is_some() {
        initial.strict.len() as u64
    } else if initial_filter != query.filter {
        repository
            .candidate_pool(&query.filter, &query.exclusions)
            .await?
            .strict
            .len() as u64
    } else {
        initial.strict.len() as u64
    };
    Ok(PreparedPractice {
        query,
        round,
        words,
        next_pool_size,
    })
}

fn seed_context(word: &Word) -> Option<PracticeFilter> {
    let level = word
        .hsk3_level
        .map(HskLevel::Hsk3)
        .or_else(|| word.hsk2_level.map(HskLevel::Hsk2))?;
    let mut part_of_speech = word.part_of_speech.clone();
    part_of_speech.sort_by_key(|pos| pos.as_str());
    part_of_speech.dedup();
    Some(PracticeFilter {
        level,
        part_of_speech,
    })
}
