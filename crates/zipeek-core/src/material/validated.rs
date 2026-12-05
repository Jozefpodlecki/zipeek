use super::{Revision, SentenceAnalysis, SentenceDraft, SentenceId};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Acceptability {
    Natural,
    Acceptable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SentenceValidationError {
    InvalidExplanation,
    InvalidPinyin,
    InvalidAnalysis(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedSentence {
    draft: SentenceDraft,
    acceptability: Acceptability,
    explanation: String,
    pinyin: String,
    analysis: SentenceAnalysis,
}

impl ValidatedSentence {
    pub fn new(
        draft: SentenceDraft,
        acceptability: Acceptability,
        explanation: String,
        pinyin: String,
        analysis: SentenceAnalysis,
    ) -> Result<Self, SentenceValidationError> {
        let meaningful = |value: &str, max_chars: usize| {
            !value.trim().is_empty()
                && value.chars().count() <= max_chars
                && !value.chars().any(char::is_control)
        };
        if !meaningful(&explanation, 600) {
            return Err(SentenceValidationError::InvalidExplanation);
        }
        if !meaningful(&pinyin, 2000)
            || !pinyin.chars().any(|character| {
                character.is_ascii_alphabetic()
                    || (('\u{00c0}'..='\u{024f}').contains(&character)
                        && character.is_alphabetic())
            })
            || pinyin.chars().any(|character| matches!(character as u32, 0x3400..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af))
        {
            return Err(SentenceValidationError::InvalidPinyin);
        }
        analysis
            .validate(draft.hanzi(), "zh-en")
            .map_err(SentenceValidationError::InvalidAnalysis)?;
        Ok(Self {
            draft,
            acceptability,
            explanation,
            pinyin,
            analysis,
        })
    }

    pub fn draft(&self) -> &SentenceDraft {
        &self.draft
    }

    pub fn acceptability(&self) -> Acceptability {
        self.acceptability
    }

    pub fn explanation(&self) -> &str {
        &self.explanation
    }

    pub fn pinyin(&self) -> &str {
        &self.pinyin
    }

    pub fn analysis(&self) -> &SentenceAnalysis {
        &self.analysis
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SentenceOrigin {
    Manual,
    Generated,
    Translation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentenceMaterial {
    id: SentenceId,
    revision: Revision,
    origin: SentenceOrigin,
    content: ValidatedSentence,
}

impl SentenceMaterial {
    pub fn new(
        id: SentenceId,
        revision: Revision,
        origin: SentenceOrigin,
        content: ValidatedSentence,
    ) -> Self {
        Self {
            id,
            revision,
            origin,
            content,
        }
    }

    pub fn id(&self) -> &SentenceId {
        &self.id
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn origin(&self) -> SentenceOrigin {
        self.origin
    }

    pub fn content(&self) -> &ValidatedSentence {
        &self.content
    }
}
