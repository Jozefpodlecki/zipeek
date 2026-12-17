use serde::Deserialize;
use zipeek_core::material::*;

use super::{AssessmentError, SentenceAssessment, validate_source};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict {
    Natural,
    Acceptable,
    NeedsContext,
    NeedsCorrection,
    Invalid,
}

pub fn validate_verdict(
    draft: &SentenceDraft,
    verdict: Verdict,
    explanation: String,
    explanation_language: LanguageCode,
    suggested_revision: Option<String>,
) -> Result<SentenceAssessment, AssessmentError> {
    validate_source(draft)?;
    let acceptability = if verdict == Verdict::Natural {
        Acceptability::Natural
    } else {
        Acceptability::Acceptable
    };
    let evidence = AcceptedSentenceEvidence::new(acceptability, explanation, explanation_language)
        .map_err(|_| AssessmentError::InvalidExplanation)?;
    match verdict {
        Verdict::Natural | Verdict::Acceptable => {
            if suggested_revision.is_some() {
                return Err(AssessmentError::InvalidVerdictPayload);
            }
            Ok(SentenceAssessment::Accepted(Box::new(ValidatedSentence::new_assessed(
                draft.clone(), evidence,
            ))))
        }
        Verdict::NeedsCorrection => {
            let revision = suggested_revision.ok_or(AssessmentError::InvalidRevision)?;
            if revision == draft.text() {
                return Err(AssessmentError::InvalidRevision);
            }
            let form = WrittenForm::new(
                draft.primary_form().language_code().clone(),
                draft.primary_form().orthography_code().clone(),
                revision,
            ).map_err(|_| AssessmentError::InvalidRevision)?;
            let suggested_revision = SentenceDraft::new(vec![form], draft.intended_meaning())
                .map_err(|_| AssessmentError::InvalidRevision)?;
            validate_source(&suggested_revision).map_err(|_| AssessmentError::InvalidRevision)?;
            Ok(SentenceAssessment::NeedsCorrection {
                explanation: evidence.explanation().to_owned(),
                suggested_revision,
            })
        }
        Verdict::NeedsContext | Verdict::Invalid => {
            if suggested_revision.is_some() {
                return Err(AssessmentError::InvalidVerdictPayload);
            }
            let explanation = evidence.explanation().to_owned();
            if verdict == Verdict::NeedsContext {
                Ok(SentenceAssessment::NeedsContext { explanation })
            } else {
                Ok(SentenceAssessment::Invalid { explanation })
            }
        }
    }
}
