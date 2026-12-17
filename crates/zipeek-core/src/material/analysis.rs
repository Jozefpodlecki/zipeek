use super::*;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use crate::LexicalReference;

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct LocalizedText {
    pub language_code: LanguageCode,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Transcription {
    pub notation_code: NotationCode,
    pub variety_code: Option<LanguageVarietyCode>,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SentencePronunciation {
    pub form_position: u32,
    pub transcription: Transcription,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TranslationKind { Natural, Literal, Intended }

impl TranslationKind {
    pub const fn code(self) -> &'static str {
        match self { Self::Natural => "natural", Self::Literal => "literal", Self::Intended => "intended" }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SentenceTranslation {
    pub language_code: LanguageCode,
    pub kind: TranslationKind,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ProficiencyAssessment {
    pub framework_code: ProficiencyFrameworkCode,
    pub level_code: ProficiencyLevelCode,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DictionaryLexicalReference {
    pub target: LexicalReference,
    pub dictionary_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct VocabularyObservation {
    pub form_position: u32,
    pub surface_text: String,
    pub span: TextSpan,
    pub meaning: Option<LocalizedText>,
    pub pronunciation: Option<Transcription>,
    pub lexical_reference: Option<DictionaryLexicalReference>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct GrammarObservation {
    pub form_position: u32,
    pub pattern: String,
    pub explanation: LocalizedText,
    pub example_fragment: String,
    pub span: TextSpan,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SentenceAnalysis {
    pub pronunciations: Vec<SentencePronunciation>,
    pub translations: Vec<SentenceTranslation>,
    pub proficiency: Vec<ProficiencyAssessment>,
    pub alternatives: Vec<String>,
    pub features: Vec<String>,
    pub nuance: Vec<String>,
    pub rationale: String,
    pub vocabulary: Vec<VocabularyObservation>,
    pub grammar: Vec<GrammarObservation>,
    pub notes: Vec<String>,
}

pub fn meaningful(value: &str, max: usize) -> bool {
    !value.trim().is_empty() && value.chars().count() <= max && !value.chars().any(char::is_control)
}

impl Transcription {
    pub fn validate(&self) -> Result<(), String> {
        if !meaningful(&self.text, 4000) { return Err("Invalid transcription".into()); }
        Ok(())
    }
}

impl SentenceAnalysis {
    pub fn translation(&self, language: &LanguageCode, kind: TranslationKind) -> Option<&str> {
        self.translations.iter().find(|item| &item.language_code == language && item.kind == kind).map(|item| item.text.as_str())
    }
    pub fn pronunciation(&self, form_position: u32, notation: &NotationCode) -> Option<&Transcription> {
        self.pronunciations.iter().find(|item| item.form_position == form_position && &item.transcription.notation_code == notation).map(|item| &item.transcription)
    }
    pub fn validate(&self, forms: &[WrittenForm]) -> Result<(), String> {
        if !meaningful(&self.rationale, 600) || self.vocabulary.len() > 256 || self.grammar.len() > 128
            || self.notes.len() > 32 || self.alternatives.len() > 16 || self.features.len() > 32 || self.nuance.len() > 32 {
            return Err("Invalid or oversized linguistic analysis".into());
        }
        for item in &self.pronunciations {
            if forms.get(item.form_position as usize).is_none() { return Err("Pronunciation has no owning written form".into()); }
            item.transcription.validate()?;
        }
        for item in &self.translations {
            if !meaningful(&item.text, 4000) { return Err("Invalid translation".into()); }
        }
        let mut frameworks = BTreeSet::new();
        if self.proficiency.iter().any(|item| !frameworks.insert(&item.framework_code)) { return Err("Duplicate proficiency framework".into()); }
        let mut occurrences = BTreeSet::new();
        for word in &self.vocabulary {
            let form = forms.get(word.form_position as usize).ok_or("Vocabulary has no owning written form")?;
            if !word.span.matches(form.text(), &word.surface_text) || !occurrences.insert((word.form_position, word.span))
                || word.meaning.as_ref().is_some_and(|value| !meaningful(&value.text, 1000)) {
                return Err("Vocabulary occurrence does not match exact written text".into());
            }
            if let Some(value) = &word.pronunciation { value.validate()?; }
            if let Some(reference) = &word.lexical_reference {
                if reference.dictionary_sha256.len() != 64 || !reference.dictionary_sha256.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) { return Err("Lexical reference requires its canonical dictionary fingerprint".into()); }
            }
        }
        for grammar in &self.grammar {
            let form = forms.get(grammar.form_position as usize).ok_or("Grammar has no owning written form")?;
            if !meaningful(&grammar.pattern, 120) || !meaningful(&grammar.explanation.text, 1000) || !grammar.span.matches(form.text(), &grammar.example_fragment) {
                return Err("Grammar occurrence does not match exact written text".into());
            }
        }
        if self.alternatives.iter().chain(&self.features).chain(&self.nuance).chain(&self.notes).any(|item| !meaningful(item, 4000)) { return Err("Invalid analysis note".into()); }
        Ok(())
    }
}
