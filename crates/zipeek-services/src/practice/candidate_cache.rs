use std::collections::BTreeSet;

use zipeek_core::{Word, WordId};
use zipeek_exercises::practice_draft::VocabularyCombination;
use zipeek_exercises::vocabulary_round::{VocabularyExerciseOptions, distinct_eligible_words};

use super::{PracticeRepository, VocabularySelection};
use crate::dictionary::DbError;

#[derive(Clone, Copy)]
pub struct VocabularyCandidateRequest<'a> {
    pub key: &'a str,
    pub source: &'a VocabularySelection,
    pub options: VocabularyExerciseOptions,
    pub seed: u64,
    pub assessed: &'a BTreeSet<WordId>,
    pub capacity: usize,
    pub refill: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CandidateCache {
    key: String,
    source: VocabularySelection,
    options: VocabularyExerciseOptions,
    seed: u64,
    offset: u32,
    exhausted: bool,
    words: Vec<Word>,
}

impl VocabularySelection {
    async fn candidate_page(
        &self,
        repository: &PracticeRepository,
        seed: u64,
        offset: u32,
        size: u32,
    ) -> Result<(Vec<Word>, u32, bool), DbError> {
        let (filters, ids, union) = match self {
            Self::Dictionary(filters) => (Some(filters), None, false),
            Self::Words(ids) => (None, Some(ids), false),
            Self::Composed {
                filters,
                words,
                combination,
            } => (
                Some(filters),
                Some(words),
                *combination == VocabularyCombination::Union,
            ),
        };
        if let Some(ids) = ids {
            if !union || (offset as usize) < ids.len() {
                let selected = ids
                    .iter()
                    .skip(offset as usize)
                    .take(size as usize)
                    .copied()
                    .collect::<BTreeSet<_>>();
                let consumed = selected.len() as u32;
                let words = if let Some(filters) = filters.filter(|_| !union) {
                    repository
                        .practice_eligible_words_in_filtered_set(filters, &selected)
                        .await?
                } else {
                    repository.practice_eligible_words_by_ids(&selected).await?
                };
                return Ok((
                    words,
                    consumed,
                    !union && offset as usize + consumed as usize >= ids.len(),
                ));
            }
            let offset = offset.saturating_sub(ids.len() as u32);
            let words = repository
                .practice_candidate_page(
                    filters.expect("Composed source has filters"),
                    ids,
                    seed,
                    offset,
                    size,
                )
                .await?;
            let consumed = words.len() as u32;
            return Ok((words, consumed, consumed < size));
        }
        let words = repository
            .practice_candidate_page(
                filters.expect("Dictionary source has filters"),
                &BTreeSet::new(),
                seed,
                offset,
                size,
            )
            .await?;
        let consumed = words.len() as u32;
        Ok((words, consumed, consumed < size))
    }
}

impl PracticeRepository {
    pub async fn vocabulary_candidates(
        &self,
        request: VocabularyCandidateRequest<'_>,
    ) -> Result<Vec<Word>, DbError> {
        let VocabularyCandidateRequest {
            key,
            source,
            options,
            seed,
            assessed,
            capacity,
            refill,
        } = request;
        if capacity == 0 || !(1..=128).contains(&refill) || capacity > 128 {
            return Err(DbError::Decode(
                "Invalid Practice candidate cache bounds".into(),
            ));
        }
        let mut cache = self
            .1
            .borrow()
            .get(key)
            .filter(|cache| {
                cache.key == key
                    && &cache.source == source
                    && cache.options == options
                    && cache.seed == seed
            })
            .cloned()
            .unwrap_or_else(|| CandidateCache {
                key: key.to_owned(),
                source: source.clone(),
                options,
                seed,
                offset: 0,
                exhausted: false,
                words: Vec::new(),
            });
        if !cache.exhausted {
            cache.words.retain(|word| !assessed.contains(&word.id));
        }
        while cache.words.len() < capacity && !cache.exhausted {
            let size = refill.min(capacity - cache.words.len()) as u32;
            let (words, consumed, exhausted) = source
                .candidate_page(self, seed, cache.offset, size)
                .await?;
            cache.offset = cache.offset.saturating_add(consumed);
            cache.exhausted = exhausted || consumed == 0 || cache.offset == u32::MAX;
            cache
                .words
                .extend(words.into_iter().filter(|word| options.accepts(word)));
            cache.words = distinct_eligible_words(
                cache.words,
                matches!(options, VocabularyExerciseOptions::WordMosaics(_)),
            );
        }
        cache.words.truncate(capacity);
        let words = cache.words.clone();
        let session = key.split(':').next();
        let mut caches = self.1.borrow_mut();
        caches.retain(|stored, _| stored.split(':').next() == session);
        caches.insert(key.to_owned(), cache);
        Ok(words)
    }
}
