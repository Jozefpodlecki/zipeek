use std::rc::Rc;

use zipeek_core::Word;

use zipeek_application::practice::{
    CharacterBuilderOptions, MosaicOptions, TypeExerciseOptions, VocabularyExerciseOptions,
};
use crate::practice::session_ui::preparation::PreparationError;
use crate::practice::{PracticeRepository};
use zipeek_application::practice::session::{PracticeSession};

use super::{VocabularySelection, type_assessment};

#[derive(Clone, PartialEq)]
pub struct VocabularyRequest {
    selection: VocabularySelection,
    options: VocabularyExerciseOptions,
    seed: u64,
}

#[derive(Clone, PartialEq)]
pub enum PreparedVocabulary {
    Type {
        word: Word,
        options: TypeExerciseOptions,
    },
    CharacterBuilder {
        word: Word,
        pool: Rc<Vec<Word>>,
        seed: u64,
        options: CharacterBuilderOptions,
    },
    WordMosaics {
        words: Vec<Word>,
        seed: u64,
        options: MosaicOptions,
    },
}

impl VocabularyRequest {
    pub fn from_session(
        saved: &PracticeSession,
        options: VocabularyExerciseOptions,
    ) -> Result<Self, PreparationError> {
        let seed = saved
            .current_step()
            .ok_or(PreparationError::Configuration)?
            .instance_seed;
        Ok(Self {
            selection: VocabularySelection::from_session(saved)?,
            options,
            seed,
        })
    }

    pub async fn prepare(
        &self,
        repository: &PracticeRepository,
    ) -> Result<PreparedVocabulary, PreparationError> {
        let words = self
            .selection
            .load(
                repository,
                matches!(self.options, VocabularyExerciseOptions::WordMosaics(_)),
            )
            .await?;
        PreparedVocabulary::new(words, self.options, self.seed)
    }
}

impl PreparedVocabulary {
    fn new(
        words: Vec<Word>,
        options: VocabularyExerciseOptions,
        seed: u64,
    ) -> Result<Self, PreparationError> {
        let words = words
            .into_iter()
            .filter(|word| match options {
                VocabularyExerciseOptions::TypeExercise(options) => {
                    type_assessment::valid_word(word, options)
                }
                VocabularyExerciseOptions::WordMosaics(options) => {
                    let length = word.simplified.chars().count();
                    options.length == 0
                        || (options.length == 4 && length >= 4)
                        || length == usize::from(options.length)
                }
                VocabularyExerciseOptions::CharacterBuilder(_) => true,
            })
            .collect::<Vec<_>>();
        let width = match options {
            VocabularyExerciseOptions::WordMosaics(options) => usize::from(options.pairs),
            VocabularyExerciseOptions::TypeExercise(_)
            | VocabularyExerciseOptions::CharacterBuilder(_) => 1,
        };
        if words.len() < width || width == 0 {
            return Err(PreparationError::InsufficientVocabulary {
                found: words.len(),
                needed: width.max(1),
            });
        }
        let index = seed as usize % words.len();
        Ok(match options {
            VocabularyExerciseOptions::TypeExercise(options) => Self::Type {
                word: words[index].clone(),
                options,
            },
            VocabularyExerciseOptions::CharacterBuilder(options) => Self::CharacterBuilder {
                word: words[index].clone(),
                pool: Rc::new(words),
                seed,
                options,
            },
            VocabularyExerciseOptions::WordMosaics(options) => Self::WordMosaics {
                words: (0..width)
                    .map(|offset| words[(index + offset) % words.len()].clone())
                    .collect(),
                seed,
                options,
            },
        })
    }
}
