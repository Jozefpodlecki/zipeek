use serde::{Deserialize, Serialize};
use std::fmt::Debug;
use thiserror::Error;
use zipeek_core::material::*;

#[derive(Debug, Error)]
pub enum SentenceBankError {
    #[error("Invalid Sentence Bank data: {0}")]
    Invalid(String),
    #[error("Sentence Bank change cannot proceed: {0}")]
    Conflict(&'static str),
    #[error("Sentence Bank read-back mismatch")]
    ReadBack,
    #[error("Sentence Bank data decoding failed: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewSentence {
    pub origin: SentenceOrigin,
    pub draft: SentenceDraft,
    pub assessment: Option<LinguisticAssessment>,
}

impl NewSentence {
    pub fn new(origin: SentenceOrigin, content: &ValidatedSentence) -> Self {
        Self {
            origin,
            draft: content.draft().clone(),
            assessment: content.assessment().cloned(),
        }
    }
    pub(super) fn persisted(&self, id: SentenceId) -> SentenceRecord {
        SentenceRecord {
            id: id.to_string(),
            revision: Revision::INITIAL.get().to_string(),
            origin: self.origin,
            draft: self.draft.clone(),
            assessment: self.assessment.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NewSentenceSet {
    pub name: String,
    pub members: Vec<String>,
}

impl NewSentenceSet {
    pub(super) fn persisted(&self, id: SentenceSetId) -> SentenceSetRecord {
        SentenceSetRecord {
            id: id.to_string(),
            revision: Revision::INITIAL.get().to_string(),
            name: self.name.clone(),
            members: self.members.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceRecord {
    pub id: String,
    pub revision: String,
    pub origin: SentenceOrigin,
    pub draft: SentenceDraft,
    pub assessment: Option<LinguisticAssessment>,
}

impl From<&SentenceMaterial> for SentenceRecord {
    fn from(material: &SentenceMaterial) -> Self {
        Self {
            id: material.id().to_string(),
            revision: material.revision().get().to_string(),
            origin: material.origin(),
            draft: material.content().draft().clone(),
            assessment: material.content().assessment().cloned(),
        }
    }
}

impl SentenceRecord {
    pub fn material(&self) -> Result<SentenceMaterial, SentenceBankError> {
        if self.assessment.as_ref().is_some_and(|assessment| assessment.sentence_revision.get().to_string() != self.revision) {
            return Err(SentenceBankError::Invalid("Assessment belongs to another sentence revision".into()));
        }
        let content = ValidatedSentence::new(self.draft.clone(), self.assessment.clone())
            .map_err(invalid_debug)?;
        Ok(SentenceMaterial::new(
            sentence_id(&self.id)?,
            revision(&self.revision)?,
            self.origin,
            content,
        ))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceSetRecord {
    pub id: String,
    pub revision: String,
    pub name: String,
    pub members: Vec<String>,
}

impl From<&SentenceSet> for SentenceSetRecord {
    fn from(set: &SentenceSet) -> Self {
        Self {
            id: set.id().to_string(),
            revision: set.revision().get().to_string(),
            name: set.name().to_owned(),
            members: set.members().iter().map(ToString::to_string).collect(),
        }
    }
}

impl SentenceSetRecord {
    pub fn collection(&self) -> Result<SentenceSet, SentenceBankError> {
        let members = self
            .members
            .iter()
            .map(|id| sentence_id(id))
            .collect::<Result<_, _>>()?;
        let set = SentenceSet::new(
            set_id(&self.id)?,
            &self.name,
            revision(&self.revision)?,
            members,
        )
        .map_err(invalid_debug)?;
        if set.name() != self.name {
            return Err(SentenceBankError::Invalid("Noncanonical set name".into()));
        }
        Ok(set)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetTarget {
    pub id: String,
    pub expected_revision: String,
}

pub(super) fn sentence_id(value: &str) -> Result<SentenceId, SentenceBankError> {
    value
        .parse()
        .map_err(|e: &str| SentenceBankError::Invalid(e.into()))
}

pub(super) fn set_id(value: &str) -> Result<SentenceSetId, SentenceBankError> {
    value
        .parse()
        .map_err(|e: &str| SentenceBankError::Invalid(e.into()))
}

pub(super) fn revision(value: &str) -> Result<Revision, SentenceBankError> {
    value
        .parse::<u64>()
        .ok()
        .filter(|n| n.to_string() == value)
        .and_then(Revision::new)
        .ok_or_else(|| SentenceBankError::Invalid("Invalid revision".into()))
}

pub(super) fn invalid_debug(error: impl Debug) -> SentenceBankError {
    SentenceBankError::Invalid(format!("{error:?}"))
}

pub(super) fn origin_key(origin: SentenceOrigin) -> &'static str {
    match origin {
        SentenceOrigin::Manual => "manual",
        SentenceOrigin::Generated => "generated",
        SentenceOrigin::Translation => "translation",
    }
}

pub(super) fn acceptability_key(value: Acceptability) -> &'static str {
    match value {
        Acceptability::Natural => "natural",
        Acceptability::Acceptable => "acceptable",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeric_identity_serde_preserves_decimal_strings_and_rejects_numbers() {
        let raw = "9223372036854775807";
        let id: SentenceId = raw.parse().unwrap();
        let encoded = serde_json::to_string(&id).unwrap();
        assert_eq!(encoded, format!("\"{raw}\""));
        assert_eq!(serde_json::from_str::<SentenceId>(&encoded).unwrap(), id);
        assert!(serde_json::from_str::<SentenceId>(raw).is_err());
        for invalid in ["0", "-1", "01", "+1", "9223372036854775808"] {
            assert!(serde_json::from_value::<SentenceId>(serde_json::json!(invalid)).is_err());
            assert!(serde_json::from_value::<SentenceSetId>(serde_json::json!(invalid)).is_err());
        }
    }
}
