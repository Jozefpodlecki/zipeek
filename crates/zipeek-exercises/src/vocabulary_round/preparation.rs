use std::rc::Rc;
use zipeek_core::Word;
use crate::character_builder::CharacterBuilderOptions;
use crate::typed_vocabulary::{self as type_assessment, TypeExerciseOptions};
use crate::word_mosaics::MosaicOptions;
use super::configuration::VocabularyExerciseOptions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InsufficientVocabulary {
    pub found: usize,
    pub needed: usize,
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

impl PreparedVocabulary {
    pub fn new(
        words: Vec<Word>,
        options: VocabularyExerciseOptions,
        seed: u64,
    ) -> Result<Self, InsufficientVocabulary> {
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
            return Err(InsufficientVocabulary {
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
