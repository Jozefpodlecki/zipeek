use std::collections::{BTreeMap, BTreeSet};

use thiserror::Error;
use zipeek_core::practice::ExerciseVariant;
use zipeek_core::{Word, WordId};
use zipeek_db::word_sets::{MAX_WORDS, MIN_PRACTICE_WORDS};
use zipeek_exercises::listening_choice::ListeningWord;
use zipeek_exercises::local_quiz::{QuizWord, compatible_candidates};
use zipeek_exercises::material::{MaterialPlan, PreparationKind};
use zipeek_exercises::practice_draft::{
    VocabularyCollectionRef, VocabularyCombination, VocabularyMaterial, VocabularySource,
};
use zipeek_exercises::vocabulary_round::distinct_eligible_words;
use zipeek_exercises::{image_questions, listening_choice};

use super::{BuilderSentenceSnapshot, PracticeExerciseOptions, SentenceSnapshot, SessionVocabulary, SessionVocabularyError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExerciseCandidateAvailability {
    pub exercise_id: String,
    pub available: Option<usize>,
    pub minimum: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GraphicMaterialCoverage {
    pub exercise_id: String,
    pub covered_words: usize,
}

impl GraphicMaterialCoverage {
    pub fn validate(&self) -> Result<(), MaterialValidationFailure> {
        if self.covered_words == 0 {
            return Err(MaterialValidationFailure::MissingGraphicMaterial(self.exercise_id.clone()));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum MaterialValidationFailure {
    #[error("Selected vocabulary has no required graphic reference coverage for {0}")]
    MissingGraphicMaterial(String),
    #[error("Cannot resolve {exercise_id} candidates: {details}")]
    InvalidCandidates {
        exercise_id: String,
        details: String,
    },
    #[error("Selected collection is empty: {0:?}")]
    EmptyCollection(VocabularyCollectionRef),
    #[error("Selected collection is unavailable: {0:?}")]
    UnavailableCollection(VocabularyCollectionRef),
    #[error("Selected explicit membership exceeds the 1,000-word limit")]
    TooManyWords,
    #[error("Selected word identities are unavailable: {0:?}")]
    UnavailableWords(BTreeSet<WordId>),
    #[error("Practice requires {minimum} eligible words; {available} available")]
    BelowMinimum { available: usize, minimum: usize },
    #[error("{exercise_id} requires {minimum} compatible candidates; {available} available")]
    InsufficientCandidates {
        exercise_id: String,
        available: usize,
        minimum: usize,
    },
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VocabularyPopulation {
    pub selected: BTreeSet<WordId>,
    pub existing: BTreeSet<WordId>,
    pub eligible: BTreeSet<WordId>,
    pub dictionary_matching: usize,
    pub dictionary_eligible: usize,
    pub matching_overlap: usize,
    pub eligible_overlap: usize,
}

impl VocabularyPopulation {
    pub fn membership(
        material: &VocabularyMaterial,
        collections: &BTreeMap<VocabularyCollectionRef, BTreeSet<WordId>>,
        recall: &[WordId],
    ) -> Result<BTreeSet<WordId>, MaterialValidationFailure> {
        let mut selected = material.individual_words.clone();
        for reference in &material.collections {
            let words = collections.get(reference).ok_or_else(|| {
                MaterialValidationFailure::UnavailableCollection(reference.clone())
            })?;
            if words.is_empty() {
                return Err(MaterialValidationFailure::EmptyCollection(
                    reference.clone(),
                ));
            }
            selected.extend(words);
        }
        if material.include_recall {
            selected.extend(recall.iter().copied());
        }
        if selected.len() > MAX_WORDS {
            return Err(MaterialValidationFailure::TooManyWords);
        }
        Ok(selected)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MaterialResolution {
    pub vocabulary: SessionVocabulary,
    pub sentences: Option<SentenceSnapshot>,
    pub builder_sentences: Option<BuilderSentenceSnapshot>,
    pub matching_builder_sentences: Option<usize>,
    pub matching_vocabulary: usize,
    pub eligible_vocabulary: usize,
    pub minimum_vocabulary: usize,
    pub candidates: Vec<ExerciseCandidateAvailability>,
    pub failures: Vec<MaterialValidationFailure>,
}

impl MaterialResolution {
    pub fn for_vocabulary(
        material: &VocabularyMaterial,
        population: VocabularyPopulation,
    ) -> Result<Self, SessionVocabularyError> {
        material
            .validate()
            .map_err(|error| SessionVocabularyError::Filters(format!("{error:?}")))?;
        if population.selected.len() > MAX_WORDS {
            return Err(SessionVocabularyError::TooLarge);
        }
        if population.dictionary_eligible > population.dictionary_matching
            || population.eligible_overlap > population.matching_overlap
            || !population.eligible.is_subset(&population.existing)
            || !population.existing.is_subset(&population.selected)
            || population.matching_overlap
                > population
                    .existing
                    .len()
                    .min(population.dictionary_matching)
            || population.eligible_overlap
                > population
                    .eligible
                    .len()
                    .min(population.dictionary_eligible)
        {
            return Err(SessionVocabularyError::Ambiguous);
        }
        let unavailable = population
            .selected
            .difference(&population.existing)
            .copied()
            .collect();
        let available = population.eligible.iter().copied().collect::<Vec<_>>();
        let (matching, eligible, vocabulary) = if let Some(filters) = &material.dictionary {
            let vocabulary = if material.combination == VocabularyCombination::FilterCollections
                && population.eligible_overlap == 0
            {
                SessionVocabulary::none()
            } else if available.is_empty() {
                SessionVocabulary::dictionary(filters.clone())?
            } else {
                SessionVocabulary::composed(filters.clone(), available, material.combination)?
            };
            if material.combination == VocabularyCombination::FilterCollections {
                (
                    population.matching_overlap,
                    population.eligible_overlap,
                    vocabulary,
                )
            } else {
                (
                    population.dictionary_matching + population.existing.len()
                        - population.matching_overlap,
                    population.dictionary_eligible + population.eligible.len()
                        - population.eligible_overlap,
                    vocabulary,
                )
            }
        } else {
            let vocabulary = if available.is_empty() {
                SessionVocabulary::none()
            } else {
                SessionVocabulary::snapshot(available)?
            };
            (
                population.existing.len(),
                population.eligible.len(),
                vocabulary,
            )
        };
        Ok(Self::new(vocabulary, matching, eligible, unavailable, true))
    }

    pub fn new(
        vocabulary: SessionVocabulary,
        matching: usize,
        eligible: usize,
        unavailable: BTreeSet<WordId>,
        required: bool,
    ) -> Self {
        let minimum = if required { MIN_PRACTICE_WORDS } else { 0 };
        let mut failures = Vec::new();
        if !unavailable.is_empty() {
            failures.push(MaterialValidationFailure::UnavailableWords(unavailable));
        }
        if eligible < minimum {
            failures.push(MaterialValidationFailure::BelowMinimum {
                available: eligible,
                minimum,
            });
        }
        Self {
            vocabulary,
            sentences: None,
            builder_sentences: None,
            matching_builder_sentences: None,
            matching_vocabulary: matching,
            eligible_vocabulary: eligible,
            minimum_vocabulary: minimum,
            candidates: Vec::new(),
            failures,
        }
    }

    pub fn ready(&self) -> bool {
        self.failures.is_empty()
    }

    pub fn add_candidates(&mut self, exercise_id: String, available: usize, minimum: usize) {
        self.candidates.push(ExerciseCandidateAvailability {
            exercise_id: exercise_id.clone(),
            available: Some(available),
            minimum,
        });
        if available < minimum {
            self.failures
                .push(MaterialValidationFailure::InsufficientCandidates {
                    exercise_id,
                    available,
                    minimum,
                });
        }
    }

    pub fn resolve_quiz_candidates(
        &mut self,
        format: ExerciseVariant,
        options: PracticeExerciseOptions,
        candidates: &[QuizWord],
    ) -> Result<(), MaterialValidationFailure> {
        let compatible = compatible_candidates(candidates, 0, format).map_err(|error| {
            MaterialValidationFailure::InvalidCandidates {
                exercise_id: format.seed_token().to_owned(),
                details: format!("{error:?}"),
            }
        })?;
        let minimum = if format.is_mcq() {
            options
                .selection_counts
                .for_answer(format.modalities().1)
                .values()
                .max()
                .map_or(1, usize::from)
        } else {
            usize::from(options.matching_pairs)
        };
        self.add_candidates(format.seed_token().to_owned(), compatible.len(), minimum);
        Ok(())
    }

    pub fn resolve_word_candidates(
        &mut self,
        plan: &MaterialPlan,
        options: PracticeExerciseOptions,
        words: &[Word],
    ) -> Result<(), MaterialValidationFailure> {
        if plan
            .vocabulary
            .as_ref()
            .is_some_and(VocabularySource::includes_acquired)
        {
            let usable = words
                .iter()
                .filter(|word| !word.simplified.trim().is_empty() && !word.pinyin.trim().is_empty())
                .count();
            self.add_candidates("acquired vocabulary".to_owned(), usable, MIN_PRACTICE_WORDS);
        }
        for exercise in &plan.exercises {
            if exercise.preparation != PreparationKind::Vocabulary
                || matches!(exercise.exercise_id, "matching" | "multiple-choice")
            {
                continue;
            }
            let pool =
                distinct_eligible_words(words.to_vec(), exercise.exercise_id == "word-mosaics");
            let (available, minimum) = if let Some(configuration) =
                options.for_exercise(exercise.exercise_id)
            {
                (
                    pool.iter()
                        .filter(|word| configuration.accepts(word))
                        .count(),
                    configuration.minimum_candidates(),
                )
            } else {
                match exercise.exercise_id {
                    "image-vocabulary" => (
                        image_questions::compatible_candidates(
                            &image_questions::candidates_from_dictionary(&pool),
                            0,
                        )
                        .map_err(|error| MaterialValidationFailure::InvalidCandidates {
                            exercise_id: exercise.exercise_id.to_owned(),
                            details: error.to_string(),
                        })?
                        .len(),
                        options.image_vocabulary.choice_count(),
                    ),
                    "listening-choice" => {
                        let candidates = pool
                            .iter()
                            .map(|word| ListeningWord {
                                id: word.id.as_i32(),
                                hanzi: word.simplified.clone(),
                            })
                            .collect::<Vec<_>>();
                        (
                            listening_choice::compatible_candidates(&candidates)
                                .map_err(|error| MaterialValidationFailure::InvalidCandidates {
                                    exercise_id: exercise.exercise_id.to_owned(),
                                    details: format!("{error:?}"),
                                })?
                                .len(),
                            3,
                        )
                    }
                    "phrase-builder" => (
                        pool.iter()
                            .filter(|word| options.phrase_builder.accepts(word))
                            .count(),
                        1,
                    ),
                    "build-hanzi" | "write-hanzi" | "character-hunt" => {
                        self.candidates.push(ExerciseCandidateAvailability {
                            exercise_id: exercise.exercise_id.to_owned(),
                            available: None,
                            minimum: 1,
                        });
                        continue;
                    }
                    _ => (pool.len(), 1),
                }
            };
            self.add_candidates(exercise.exercise_id.to_owned(), available, minimum);
        }
        Ok(())
    }
}
