mod prompt;
mod schema;

use serde::{Deserialize, Deserializer};
use zipeek_core::material::{
    Acceptability, SentenceDraft, SentenceValidationError, ValidatedSentence, WrittenForm,
};

use crate::sentence_analysis::SentenceAnalysis;

pub use prompt::messages;
pub use schema::json_schema;

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Natural,
    Acceptable,
    NeedsContext,
    NeedsCorrection,
    Invalid,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SentenceAssessment {
    Accepted(Box<ValidatedSentence>),
    NeedsContext {
        explanation: String,
    },
    NeedsCorrection {
        explanation: String,
        suggested_revision: SentenceDraft,
    },
    Invalid {
        explanation: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssessmentError {
    ResponseTooLarge,
    UnsupportedLanguage,
    InvalidDraft,
    InvalidJson(String),
    SourceMismatch,
    ContextMismatch,
    InvalidExplanation,
    InvalidVerdictPayload,
    InvalidPinyin,
    InvalidRevision,
    InvalidAnalysis(String),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireAssessment {
    source: String,
    #[serde(deserialize_with = "required_nullable")]
    intended_meaning: Option<String>,
    verdict: Verdict,
    explanation: String,
    #[serde(deserialize_with = "required_nullable")]
    suggested_revision: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    pinyin: Option<String>,
    #[serde(deserialize_with = "required_nullable")]
    analysis: Option<SentenceAnalysis>,
}

fn required_nullable<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

fn meaningful(value: &str, max_chars: usize) -> bool {
    !value.trim().is_empty()
        && value.chars().count() <= max_chars
        && !value.chars().any(char::is_control)
}

pub fn validate_request(draft: &SentenceDraft) -> Result<(), AssessmentError> {
    if draft.primary_form().language_code().as_str() != "cmn" {
        return Err(AssessmentError::UnsupportedLanguage);
    }
    SentenceDraft::new_mandarin(draft.text(), draft.intended_meaning())
        .map_err(|_| AssessmentError::InvalidDraft)?;
    Ok(())
}

pub fn parse(raw: &str, draft: &SentenceDraft) -> Result<SentenceAssessment, AssessmentError> {
    validate_request(draft)?;
    if raw.len() > 40_000 {
        return Err(AssessmentError::ResponseTooLarge);
    }
    let response: WireAssessment = serde_json::from_str(raw)
        .map_err(|error| AssessmentError::InvalidJson(error.to_string()))?;
    if response.source != draft.text() {
        return Err(AssessmentError::SourceMismatch);
    }
    if response.intended_meaning.as_deref() != draft.intended_meaning() {
        return Err(AssessmentError::ContextMismatch);
    }
    if !meaningful(&response.explanation, 600) {
        return Err(AssessmentError::InvalidExplanation);
    }
    let WireAssessment {
        verdict,
        explanation,
        suggested_revision,
        pinyin,
        analysis,
        ..
    } = response;
    match verdict {
        Verdict::Natural | Verdict::Acceptable => {
            if suggested_revision.is_some() {
                return Err(AssessmentError::InvalidVerdictPayload);
            }
            let pinyin = pinyin.ok_or(AssessmentError::InvalidPinyin)?;
            let analysis = analysis.ok_or(AssessmentError::InvalidVerdictPayload)?;
            let acceptability = if verdict == Verdict::Natural {
                Acceptability::Natural
            } else {
                Acceptability::Acceptable
            };
            let sentence = ValidatedSentence::new_mandarin(
                draft.clone(),
                acceptability,
                explanation,
                pinyin,
                analysis,
            )
            .map_err(|error| match error {
                SentenceValidationError::InvalidExplanation => AssessmentError::InvalidExplanation,
                SentenceValidationError::InvalidPinyin => AssessmentError::InvalidPinyin,
                SentenceValidationError::InvalidAnalysis(error) => {
                    AssessmentError::InvalidAnalysis(error)
                }
            })?;
            Ok(SentenceAssessment::Accepted(Box::new(sentence)))
        }
        Verdict::NeedsCorrection => {
            if pinyin.is_some() || analysis.is_some() {
                return Err(AssessmentError::InvalidVerdictPayload);
            }
            let revision = suggested_revision.ok_or(AssessmentError::InvalidRevision)?;
            let form = WrittenForm::new(
                draft.primary_form().language_code().clone(),
                draft.primary_form().orthography_code().clone(),
                revision,
            )
            .map_err(|_| AssessmentError::InvalidRevision)?;
            let suggested_revision = SentenceDraft::new(vec![form], draft.intended_meaning())
                .map_err(|_| AssessmentError::InvalidRevision)?;
            validate_request(&suggested_revision).map_err(|_| AssessmentError::InvalidRevision)?;
            if suggested_revision == *draft {
                return Err(AssessmentError::InvalidRevision);
            }
            Ok(SentenceAssessment::NeedsCorrection {
                explanation,
                suggested_revision,
            })
        }
        Verdict::NeedsContext | Verdict::Invalid => {
            if suggested_revision.is_some() || pinyin.is_some() || analysis.is_some() {
                return Err(AssessmentError::InvalidVerdictPayload);
            }
            if verdict == Verdict::NeedsContext {
                Ok(SentenceAssessment::NeedsContext { explanation })
            } else {
                Ok(SentenceAssessment::Invalid { explanation })
            }
        }
    }
}

#[cfg(test)]
mod tests;
