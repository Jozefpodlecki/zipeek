#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod cedict;
pub mod hanzi_composition;
mod hsk;
pub mod material;
mod part_of_speech;
mod personal_name_kind;
mod pinyin;
pub mod practice;
pub mod round;
pub mod seeded_random;
pub mod sentence_tiles;
mod word;

pub use hsk::{Hsk2Level, Hsk3Level, HskLevel, HskLevelError, HskSystem};
pub use part_of_speech::{PartOfSpeech, PartOfSpeechError};
pub use personal_name_kind::PersonalNameKind;
pub use pinyin::{
    PinyinMatch, PinyinSearch, PinyinTone, display_pinyin, format_pinyin_syllable, normalize_for_comparison, pinyin_candidates,
};
pub use practice::ExerciseVariant;
pub use word::{Word, WordId, WordIdError};

mod canonical_identity;
pub use canonical_identity::*;
