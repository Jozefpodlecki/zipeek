use super::configuration::VocabularyExerciseOptions;
use crate::character_builder::CharacterBuilderOptions;
use crate::typed_vocabulary::{self as type_assessment, TypeExerciseOptions};
use crate::word_mosaics::MosaicOptions;
use std::rc::Rc;
use zipeek_core::Word;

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
        Self::prepare(words, options, seed, false)
    }

    pub fn new_ranked(
        words: Vec<Word>,
        options: VocabularyExerciseOptions,
        seed: u64,
    ) -> Result<Self, InsufficientVocabulary> {
        Self::prepare(words, options, seed, true)
    }

    fn prepare(
        words: Vec<Word>,
        options: VocabularyExerciseOptions,
        seed: u64,
        ranked: bool,
    ) -> Result<Self, InsufficientVocabulary> {
        let words = words
            .into_iter()
            .filter(|word| options.accepts(word))
            .collect::<Vec<_>>();
        let width = options.minimum_candidates();
        if words.len() < width || width == 0 {
            return Err(InsufficientVocabulary {
                found: words.len(),
                needed: width.max(1),
            });
        }
        let index = if ranked { 0 } else { (seed % words.len() as u64) as usize };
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

impl VocabularyExerciseOptions {
    pub fn accepts(self, word: &Word) -> bool {
        match self {
            Self::TypeExercise(options) => type_assessment::valid_word(word, options),
            Self::WordMosaics(options) => {
                let length = word.simplified.chars().count();
                options.length == 0
                    || (options.length == 4 && length >= 4)
                    || length == usize::from(options.length)
            }
            Self::CharacterBuilder(_) => true,
        }
    }
    pub fn minimum_candidates(self) -> usize {
        match self {
            Self::WordMosaics(options) => usize::from(options.pairs),
            Self::TypeExercise(_) | Self::CharacterBuilder(_) => 1,
        }
    }
}
