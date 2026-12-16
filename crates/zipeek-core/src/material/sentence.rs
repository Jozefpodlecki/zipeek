use super::mandarin::contains_han;
use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceDraftError {
    InvalidText,
    MissingHanzi,
    InvalidContext,
    InvalidForms,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "SentenceDraftInput")]
pub struct SentenceDraft {
    forms: Vec<WrittenForm>,
    intended_meaning: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SentenceDraftInput {
    forms: Vec<WrittenForm>,
    intended_meaning: Option<String>,
}

impl TryFrom<SentenceDraftInput> for SentenceDraft {
    type Error = &'static str;
    fn try_from(value: SentenceDraftInput) -> Result<Self, Self::Error> {
        Self::new(value.forms, value.intended_meaning.as_deref())
            .map_err(|_| "Invalid sentence forms or context")
    }
}

impl SentenceDraft {
    pub const MAX_CONTEXT_CHARS: usize = 1000;

    pub fn new(
        forms: Vec<WrittenForm>,
        intended_meaning: Option<&str>,
    ) -> Result<Self, SentenceDraftError> {
        let Some(primary) = forms.first() else {
            return Err(SentenceDraftError::InvalidForms);
        };
        let mut keys = BTreeSet::new();
        if forms.iter().any(|form| {
            form.language_code() != primary.language_code()
                || !keys.insert((form.orthography_code(), form.normalized_text()))
        }) {
            return Err(SentenceDraftError::InvalidForms);
        }
        let intended_meaning = intended_meaning
            .map(str::trim)
            .filter(|value| !value.is_empty());
        if intended_meaning.is_some_and(|value| {
            value.chars().count() > Self::MAX_CONTEXT_CHARS || value.chars().any(char::is_control)
        }) {
            return Err(SentenceDraftError::InvalidContext);
        }
        Ok(Self {
            forms,
            intended_meaning: intended_meaning.map(str::to_owned),
        })
    }

    pub fn new_mandarin(
        text: &str,
        intended_meaning: Option<&str>,
    ) -> Result<Self, SentenceDraftError> {
        let text = text.trim();
        if text.chars().count() > 500 {
            return Err(SentenceDraftError::InvalidText);
        }
        if !contains_han(text) {
            return Err(SentenceDraftError::MissingHanzi);
        }
        let form = WrittenForm::new(
            "cmn"
                .parse()
                .map_err(|_| SentenceDraftError::InvalidForms)?,
            "simplified"
                .parse()
                .map_err(|_| SentenceDraftError::InvalidForms)?,
            text.to_owned(),
        )
        .map_err(|_| SentenceDraftError::InvalidText)?;
        Self::new(vec![form], intended_meaning)
    }
    pub fn forms(&self) -> &[WrittenForm] {
        &self.forms
    }
    pub fn primary_form(&self) -> &WrittenForm {
        &self.forms[0]
    }
    pub fn text(&self) -> &str {
        self.primary_form().text()
    }
    pub fn intended_meaning(&self) -> Option<&str> {
        self.intended_meaning.as_deref()
    }
}
