use serde::{Deserialize, Serialize};
use thiserror::Error;
use zipeek_core::material::{
    Acceptability, Revision, SentenceAnalysis, SentenceDraft, SentenceId, SentenceMaterial,
    SentenceOrigin, SentenceSet, SentenceSetId, ValidatedSentence,
};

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

/// Wire representation. IDs and revisions are strings to preserve the complete u64
/// revision across JavaScript. Conversion always revalidates the domain content.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SentenceRecord {
    pub id: String,
    pub revision: String,
    pub origin: SentenceOrigin,
    pub hanzi: String,
    pub intended_meaning: Option<String>,
    pub acceptability: Acceptability,
    pub explanation: String,
    pub pinyin: String,
    pub analysis: SentenceAnalysis,
}

impl From<&SentenceMaterial> for SentenceRecord {
    fn from(material: &SentenceMaterial) -> Self {
        let content = material.content();
        Self {
            id: material.id().to_string(),
            revision: material.revision().get().to_string(),
            origin: material.origin(),
            hanzi: content.draft().hanzi().to_owned(),
            intended_meaning: content.draft().intended_meaning().map(str::to_owned),
            acceptability: content.acceptability(),
            explanation: content.explanation().to_owned(),
            pinyin: content.pinyin().to_owned(),
            analysis: content.analysis().clone(),
        }
    }
}

impl SentenceRecord {
    pub fn material(&self) -> Result<SentenceMaterial, SentenceBankError> {
        let id = sentence_id(&self.id)?;
        let revision = revision(&self.revision)?;
        let draft = SentenceDraft::new(&self.hanzi, self.intended_meaning.as_deref())
            .map_err(invalid_debug)?;
        if draft.hanzi() != self.hanzi
            || draft.intended_meaning() != self.intended_meaning.as_deref()
        {
            return Err(SentenceBankError::Invalid(
                "Noncanonical sentence draft".into(),
            ));
        }
        let content = ValidatedSentence::new(
            draft,
            self.acceptability,
            self.explanation.clone(),
            self.pinyin.clone(),
            self.analysis.clone(),
        )
        .map_err(invalid_debug)?;
        Ok(SentenceMaterial::new(id, revision, self.origin, content))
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

pub(super) fn invalid_debug(error: impl std::fmt::Debug) -> SentenceBankError {
    SentenceBankError::Invalid(format!("{error:?}"))
}

/// Conservative duplicate key: preserve internal punctuation and meaningful spaces.
/// Collapse runs of whitespace and normalise equivalent terminal punctuation only.
pub(super) fn sentence_key(hanzi: &str) -> String {
    let mut key = hanzi.split_whitespace().collect::<Vec<_>>().join(" ");
    let replacement = match key.chars().last() {
        Some('.') => Some('。'),
        Some('?') => Some('？'),
        Some('!') => Some('！'),
        _ => None,
    };
    if let Some(replacement) = replacement {
        key.pop();
        key.push(replacement);
    }
    key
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
    fn duplicate_key_preserves_meaningful_text() {
        assert_eq!(sentence_key(" 我  去北京. "), "我 去北京。");
        assert_ne!(sentence_key("我去北京。"), sentence_key("我去北京？"));
        assert_ne!(sentence_key("价格是3.5元。"), sentence_key("价格是35元。"));
        assert!(revision("01").is_err());
        assert_eq!(revision(&u64::MAX.to_string()).unwrap().get(), u64::MAX);
    }
}
