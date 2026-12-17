use crate::ModelProvenance;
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
    InvalidAnalysis(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinguisticAssessment {
    pub sentence_revision: Revision,
    pub acceptability: Option<Acceptability>,
    pub explanation: LocalizedText,
    pub provenance: Option<ModelProvenance>,
    pub methodology: Option<String>,
    pub analysis: SentenceAnalysis,
}

impl LinguisticAssessment {
    pub fn validate(&self, draft: &SentenceDraft) -> Result<(), SentenceValidationError> {
        if !meaningful(&self.explanation.text, 600) { return Err(SentenceValidationError::InvalidExplanation); }
        if self.provenance.as_ref().is_some_and(|item| !meaningful(&item.provider, 2000) || !meaningful(&item.model, 256)) {
            return Err(SentenceValidationError::InvalidAnalysis("Invalid provider/model provenance".into()));
        }
        if self.methodology.as_ref().is_some_and(|value| !meaningful(value, 96)) { return Err(SentenceValidationError::InvalidAnalysis("Invalid assessment methodology identity".into())); }
        self.analysis.validate(draft.forms()).map_err(SentenceValidationError::InvalidAnalysis)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidatedSentence {
    draft: SentenceDraft,
    assessment: Option<LinguisticAssessment>,
}

impl ValidatedSentence {
    pub fn new(draft: SentenceDraft, assessment: Option<LinguisticAssessment>) -> Result<Self, SentenceValidationError> {
        if let Some(assessment) = &assessment { assessment.validate(&draft)?; }
        Ok(Self { draft, assessment })
    }
    pub fn into_parts(self) -> (SentenceDraft, Option<LinguisticAssessment>) { (self.draft, self.assessment) }
    pub fn draft(&self) -> &SentenceDraft { &self.draft }
    pub fn assessment(&self) -> Option<&LinguisticAssessment> { self.assessment.as_ref() }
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
