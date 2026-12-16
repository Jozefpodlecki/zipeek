use super::mandarin::contains_han;
use super::*;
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MandarinSentenceAssessment {
    pub acceptability: Acceptability,
    pub explanation: String,
    pub pinyin: String,
    pub analysis: SentenceAnalysis,
}

impl MandarinSentenceAssessment {
    pub fn validate(&self, draft: &SentenceDraft) -> Result<(), SentenceValidationError> {
        if draft.primary_form().language_code().as_str() != "cmn"
            || !contains_han(draft.text())
            || draft.text().chars().count() > 500
        {
            return Err(SentenceValidationError::InvalidAnalysis(
                "Mandarin assessment requires bounded Mandarin Han text".into(),
            ));
        }
        let meaningful = |value: &str, max_chars: usize| {
            !value.trim().is_empty()
                && value.chars().count() <= max_chars
                && !value.chars().any(char::is_control)
        };
        if !meaningful(&self.explanation, 600) {
            return Err(SentenceValidationError::InvalidExplanation);
        }
        if !meaningful(&self.pinyin, 2000)
            || !self.pinyin.chars().any(|character| {
                character.is_ascii_alphabetic()
                    || (('\u{00c0}'..='\u{024f}').contains(&character) && character.is_alphabetic())
            })
            || contains_han(&self.pinyin)
        {
            return Err(SentenceValidationError::InvalidPinyin);
        }
        self.analysis
            .validate(draft.text(), "zh-en")
            .map_err(SentenceValidationError::InvalidAnalysis)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedSentence {
    draft: SentenceDraft,
    mandarin_assessment: Option<MandarinSentenceAssessment>,
}

impl ValidatedSentence {
    pub fn new(
        draft: SentenceDraft,
        mandarin_assessment: Option<MandarinSentenceAssessment>,
    ) -> Result<Self, SentenceValidationError> {
        if let Some(assessment) = &mandarin_assessment {
            assessment.validate(&draft)?;
        }
        Ok(Self {
            draft,
            mandarin_assessment,
        })
    }
    pub fn new_mandarin(
        draft: SentenceDraft,
        acceptability: Acceptability,
        explanation: String,
        pinyin: String,
        analysis: SentenceAnalysis,
    ) -> Result<Self, SentenceValidationError> {
        Self::new(
            draft,
            Some(MandarinSentenceAssessment {
                acceptability,
                explanation,
                pinyin,
                analysis,
            }),
        )
    }
    pub fn draft(&self) -> &SentenceDraft {
        &self.draft
    }
    pub fn mandarin_assessment(&self) -> Option<&MandarinSentenceAssessment> {
        self.mandarin_assessment.as_ref()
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
