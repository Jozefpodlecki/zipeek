use std::collections::{BTreeSet, HashMap};

use crate::dictionary::DbError;
use thiserror::Error;
use zipeek_application::practice::session::PracticeSession;
use zipeek_application::practice::*;
use zipeek_core::*;
use zipeek_exercises::local_quiz::QuizWord;
use zipeek_exercises::practice_draft::*;
use zipeek_exercises::vocabulary_round::distinct_eligible_words;

use super::PracticeRepository;

const DICTIONARY_SAMPLE_LIMIT: u32 = 128;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VocabularySelection {
    Words(BTreeSet<WordId>),
    Dictionary(DictionaryFilters),
    Composed {
        filters: DictionaryFilters,
        words: BTreeSet<WordId>,
        combination: VocabularyCombination,
    },
}

#[derive(Debug, Error)]
pub enum VocabularySelectionError {
    #[error("Choose a vocabulary source in Practice setup")]
    Missing,
    #[error(transparent)]
    Source(#[from] SessionVocabularyError),
}

fn append_unique(mut primary: Vec<Word>, additional: Vec<Word>) -> Vec<Word> {
    let mut seen = primary.iter().map(|word| word.id).collect::<BTreeSet<_>>();
    primary.extend(additional.into_iter().filter(|word| seen.insert(word.id)));
    primary.sort_by_key(|word| word.id);
    primary
}

impl VocabularySelection {
    pub fn from_session(session: &PracticeSession) -> Result<Self, VocabularySelectionError> {
        Self::from_vocabulary(&session.vocabulary)
    }

    pub fn from_vocabulary(
        vocabulary: &SessionVocabulary,
    ) -> Result<Self, VocabularySelectionError> {
        if let Some((filters, words, combination)) = vocabulary.composition() {
            Ok(Self::Composed {
                filters: filters.clone(),
                words: words.iter().copied().collect(),
                combination,
            })
        } else if let Some(filters) = vocabulary.filters() {
            Ok(Self::Dictionary(filters.clone()))
        } else if let Some(words) = vocabulary.words() {
            Ok(Self::Words(words.iter().copied().collect()))
        } else {
            Err(VocabularySelectionError::Missing)
        }
    }

    pub fn from_query(query: &HashMap<String, String>) -> Result<Self, VocabularySelectionError> {
        Self::from_vocabulary(&SessionVocabulary::from_query(query)?)
    }

    pub fn filters(&self) -> Option<&DictionaryFilters> {
        match self {
            Self::Dictionary(filters)
            | Self::Composed {
                filters,
                combination: VocabularyCombination::FilterCollections,
                ..
            } => Some(filters),
            _ => None,
        }
    }

    pub async fn load_exact(&self, repository: &PracticeRepository) -> Result<Vec<Word>, DbError> {
        match self {
            Self::Words(ids) => repository.practice_eligible_words_by_ids(ids).await,
            Self::Dictionary(filters) => {
                repository
                    .practice_exact_pool_for_filters(filters, &BTreeSet::new())
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::Union,
            } => {
                let explicit = repository.practice_eligible_words_by_ids(words).await?;
                let dictionary = repository
                    .practice_exact_pool_for_filters(filters, words)
                    .await?;
                Ok(append_unique(explicit, dictionary))
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::FilterCollections,
            } => {
                repository
                    .practice_eligible_words_in_filtered_set(filters, words)
                    .await
            }
        }
    }

    pub async fn load_targets(
        &self,
        repository: &PracticeRepository,
        targets: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        let mut words = Vec::new();
        let targets = targets.iter().copied().collect::<Vec<_>>();
        for chunk in targets.chunks(64) {
            words.extend(
                self.load_target_batch(repository, &chunk.iter().copied().collect())
                    .await?,
            );
        }
        Ok(words)
    }

    async fn load_target_batch(
        &self,
        repository: &PracticeRepository,
        targets: &BTreeSet<WordId>,
    ) -> Result<Vec<Word>, DbError> {
        match self {
            Self::Words(ids) => {
                repository
                    .practice_eligible_words_by_ids(&ids.intersection(targets).copied().collect())
                    .await
            }
            Self::Dictionary(filters) => {
                repository
                    .practice_eligible_words_in_filtered_set(filters, targets)
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::FilterCollections,
            } => {
                repository
                    .practice_eligible_words_in_filtered_set(
                        filters,
                        &words.intersection(targets).copied().collect(),
                    )
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::Union,
            } => {
                let explicit = repository
                    .practice_eligible_words_by_ids(&words.intersection(targets).copied().collect())
                    .await?;
                let dictionary = repository
                    .practice_eligible_words_in_filtered_set(
                        filters,
                        &targets.difference(words).copied().collect(),
                    )
                    .await?;
                Ok(append_unique(explicit, dictionary))
            }
        }
    }

    pub async fn quiz_targets(
        &self,
        repository: &PracticeRepository,
        targets: &BTreeSet<WordId>,
        seed: u64,
    ) -> Result<Vec<QuizWord>, DbError> {
        let words = self.load_targets(repository, targets).await?;
        if let Self::Composed {
            filters,
            words: explicit,
            combination: VocabularyCombination::Union,
        } = self
        {
            let (explicit_words, dictionary_words): (Vec<_>, Vec<_>) = words
                .into_iter()
                .partition(|word| explicit.contains(&word.id));
            let mut candidates = repository
                .quiz_vocabulary(&explicit_words, None, seed, false)
                .await?;
            candidates.extend(
                repository
                    .quiz_vocabulary(&dictionary_words, Some(filters), seed, false)
                    .await?,
            );
            return Ok(candidates);
        }
        repository
            .quiz_vocabulary(&words, self.filters(), seed, false)
            .await
    }

    pub async fn load_for_quiz(
        &self,
        repository: &PracticeRepository,
        seed: Option<u64>,
    ) -> Result<Vec<Word>, DbError> {
        match self {
            Self::Words(ids) => repository.practice_eligible_words_by_ids(ids).await,
            Self::Dictionary(filters) => {
                repository
                    .practice_eligible_words_for_filters(
                        filters,
                        DICTIONARY_SAMPLE_LIMIT,
                        seed,
                        &BTreeSet::new(),
                    )
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::Union,
            } => {
                let explicit = repository.practice_eligible_words_by_ids(words).await?;
                let dictionary = repository
                    .practice_eligible_words_for_filters(
                        filters,
                        DICTIONARY_SAMPLE_LIMIT,
                        seed,
                        words,
                    )
                    .await?;
                Ok(append_unique(explicit, dictionary))
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::FilterCollections,
            } => {
                repository
                    .practice_eligible_words_in_filtered_set(filters, words)
                    .await
            }
        }
    }

    pub async fn quiz_candidates(
        &self,
        repository: &PracticeRepository,
        seed: u64,
        visual: bool,
    ) -> Result<Vec<QuizWord>, DbError> {
        let words = if visual {
            self.load_for_visual_quiz(repository, seed).await?
        } else {
            self.load_for_quiz(repository, Some(seed)).await?
        };
        if let Self::Composed {
            filters,
            words: explicit,
            combination: VocabularyCombination::Union,
        } = self
        {
            let (explicit_words, dictionary_words): (Vec<_>, Vec<_>) = words
                .into_iter()
                .partition(|word| explicit.contains(&word.id));
            let mut candidates = if explicit_words.is_empty() {
                Vec::new()
            } else {
                repository
                    .quiz_vocabulary(&explicit_words, None, seed, visual)
                    .await?
            };
            if !dictionary_words.is_empty() {
                candidates.extend(
                    repository
                        .quiz_vocabulary(&dictionary_words, Some(filters), seed, visual)
                        .await?,
                );
            }
            candidates.sort_by_key(|word| word.id);
            return Ok(candidates);
        }
        repository
            .quiz_vocabulary(&words, self.filters(), seed, visual)
            .await
    }

    pub async fn load_for_visual_quiz(
        &self,
        repository: &PracticeRepository,
        seed: u64,
    ) -> Result<Vec<Word>, DbError> {
        let empty = BTreeSet::new();
        match self {
            Self::Words(ids) => repository.visual_words(None, Some(ids), &empty, seed).await,
            Self::Dictionary(filters) => {
                repository
                    .visual_words(Some(filters), None, &empty, seed)
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::FilterCollections,
            } => {
                repository
                    .visual_words(Some(filters), Some(words), &empty, seed)
                    .await
            }
            Self::Composed {
                filters,
                words,
                combination: VocabularyCombination::Union,
            } => {
                let explicit = repository
                    .visual_words(None, Some(words), &empty, seed)
                    .await?;
                let dictionary = repository
                    .visual_words(Some(filters), None, words, seed)
                    .await?;
                Ok(append_unique(explicit, dictionary))
            }
        }
    }

    pub async fn load(
        &self,
        repository: &PracticeRepository,
        unique_meanings: bool,
        seed: Option<u64>,
    ) -> Result<Vec<Word>, DbError> {
        Ok(distinct_eligible_words(
            self.load_for_quiz(repository, seed).await?,
            unique_meanings,
        ))
    }
}

#[derive(Debug, Error)]
pub enum VocabularyLoadError {
    #[error(transparent)]
    Selection(#[from] VocabularySelectionError),
    #[error(transparent)]
    Dictionary(#[from] DbError),
}

impl PracticeRepository {
    pub async fn load_words(
        &self,
        query: &HashMap<String, String>,
        unique_meanings: bool,
        seed: Option<u64>,
    ) -> Result<Vec<Word>, VocabularyLoadError> {
        Ok(VocabularySelection::from_query(query)?
            .load(self, unique_meanings, seed)
            .await?)
    }
}
