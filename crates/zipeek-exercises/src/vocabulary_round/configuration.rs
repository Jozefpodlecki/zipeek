use zipeek_pedagogy::learning::assessment::AssessmentCapability;

use crate::answer_policy::AnswerPolicy;
use crate::character_builder::*;
use crate::typed_vocabulary::{TypeExerciseOptions, capability};
use crate::word_mosaics::MosaicOptions;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VocabularyExerciseOptions {
    CharacterBuilder(CharacterBuilderOptions),
    TypeExercise(TypeExerciseOptions),
    WordMosaics(MosaicOptions),
}

impl VocabularyExerciseOptions {
    pub fn capability(self) -> AssessmentCapability {
        match self {
            Self::CharacterBuilder(_) => AssessmentCapability::CharacterSequenceConstruction,
            Self::TypeExercise(options) => capability(options.answer_kind),
            Self::WordMosaics(_) => AssessmentCapability::VocabularyMeaningMatching,
        }
    }

    pub fn retry_incorrect(self) -> bool {
        match self {
            Self::CharacterBuilder(options) => {
                options.answer_policy == AnswerPolicy::RetryUntilCorrect
            }
            Self::TypeExercise(options) => options.answer_policy == AnswerPolicy::RetryUntilCorrect,
            Self::WordMosaics(_) => false,
        }
    }

    pub fn show_hint(self) -> bool {
        matches!(
            self,
            Self::TypeExercise(TypeExerciseOptions {
                show_hint: true,
                ..
            })
        )
    }

    pub fn automatic_check(self) -> bool {
        matches!(
            self,
            Self::CharacterBuilder(CharacterBuilderOptions {
                automatic_check: true,
                ..
            })
        )
    }

    pub fn show_audio(self) -> bool {
        matches!(
            self,
            Self::CharacterBuilder(CharacterBuilderOptions {
                audio: AudioPreference::Manual,
                ..
            })
        )
    }
}
