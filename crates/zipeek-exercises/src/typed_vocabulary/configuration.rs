use serde::{Deserialize, Serialize};
use crate::answer_policy::AnswerPolicy;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypedAnswerKind {
    #[default]
    Pinyin,
    Hanzi,
    EnglishGloss,
    ChineseMeaning,
}

impl TypedAnswerKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Pinyin => "Pinyin reading",
            Self::Hanzi => "Hanzi characters",
            Self::EnglishGloss => "English gloss",
            Self::ChineseMeaning => "Chinese meaning",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Pinyin => "pinyin",
            Self::Hanzi => "hanzi",
            Self::EnglishGloss => "english-gloss",
            Self::ChineseMeaning => "chinese-meaning",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypePromptKind {
    #[default]
    Hanzi,
    Pinyin,
    EnglishMeaning,
}

impl TypePromptKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hanzi => "Hanzi",
            Self::Pinyin => "Pinyin",
            Self::EnglishMeaning => "English meaning",
        }
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Hanzi => "hanzi",
            Self::Pinyin => "pinyin",
            Self::EnglishMeaning => "english-meaning",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TypeExerciseOptions {
    pub answer_policy: AnswerPolicy,
    pub show_hint: bool,
    pub prompt_kind: TypePromptKind,
    pub answer_kind: TypedAnswerKind,
}

impl Default for TypeExerciseOptions {
    fn default() -> Self {
        Self {
            answer_policy: AnswerPolicy::Advance,
            show_hint: false,
            prompt_kind: TypePromptKind::Hanzi,
            answer_kind: TypedAnswerKind::Pinyin,
        }
    }
}

impl TypeExerciseOptions {
    pub fn with_prompt_kind(self, prompt_kind: TypePromptKind) -> Self {
        let candidate = Self { prompt_kind, ..self };
        if candidate.valid() {
            candidate
        } else {
            self
        }
    }

    pub fn valid(self) -> bool {
        match (self.prompt_kind, self.answer_kind) {
            (TypePromptKind::Hanzi, TypedAnswerKind::Pinyin | TypedAnswerKind::EnglishGloss)
            | (
                TypePromptKind::Pinyin,
                TypedAnswerKind::Hanzi
                | TypedAnswerKind::EnglishGloss
                | TypedAnswerKind::ChineseMeaning,
            )
            | (
                TypePromptKind::EnglishMeaning,
                TypedAnswerKind::Pinyin | TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning,
            ) => true,
            _ => false,
        }
    }

    pub fn with_answer_kind(mut self, answer_kind: TypedAnswerKind) -> Self {
        self.answer_kind = answer_kind;
        if !self.valid() {
            self.prompt_kind = match answer_kind {
                TypedAnswerKind::Pinyin | TypedAnswerKind::EnglishGloss => TypePromptKind::Hanzi,
                TypedAnswerKind::Hanzi | TypedAnswerKind::ChineseMeaning => {
                    TypePromptKind::EnglishMeaning
                }
            };
        }
        self
    }
}
