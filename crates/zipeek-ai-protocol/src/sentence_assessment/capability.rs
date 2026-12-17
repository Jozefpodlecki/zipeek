use zipeek_core::material::*;
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssessmentCapability { MandarinEnglish }

#[derive(Clone, Copy)]
pub struct AssessmentRegistration {
    pub capability: AssessmentCapability,
    pub source_language: &'static str,
    pub explanation_language: &'static str,
    pub translation_language: &'static str,
    pub implementation: &'static dyn SentenceLanguageCapability,
}

pub struct AssessmentRegistry<'a> { registrations: &'a [AssessmentRegistration] }

impl<'a> AssessmentRegistry<'a> {
    pub fn new(registrations: &'a [AssessmentRegistration]) -> Self { Self { registrations } }
    pub fn for_language(&self, language: &LanguageCode) -> Result<&'a AssessmentRegistration, AssessmentError> {
        self.unique(self.registrations.iter().filter(|item| item.source_language == language.as_str()))
    }
    fn unique(&self, mut registrations: impl Iterator<Item = &'a AssessmentRegistration>) -> Result<&'a AssessmentRegistration, AssessmentError> {
        let registration = registrations.next().ok_or(AssessmentError::UnsupportedLanguage)?;
        if registrations.next().is_some() { return Err(AssessmentError::AmbiguousCapability); }
        Ok(registration)
    }
    pub fn select(&self, draft: &SentenceDraft, explanation_language: &LanguageCode, translation_language: &LanguageCode) -> Result<&'a AssessmentRegistration, AssessmentError> {
        self.unique(self.registrations.iter().filter(|item| item.source_language == draft.primary_form().language_code().as_str() && item.explanation_language == explanation_language.as_str() && item.translation_language == translation_language.as_str()))
    }
}

pub fn product_assessment(draft: &SentenceDraft) -> Result<&'static AssessmentRegistration, AssessmentError> {
    product_registry().for_language(draft.primary_form().language_code())
}

impl AssessmentCapability {
    pub fn select(draft: &SentenceDraft, explanation_language: &LanguageCode, translation_language: &LanguageCode) -> Result<Self, AssessmentError> {
        Ok(product_registry().select(draft, explanation_language, translation_language)?.capability)
    }
    pub fn product_default(draft: &SentenceDraft) -> Result<Self, AssessmentError> { Ok(product_assessment(draft)?.capability) }
    pub fn validate(self, draft: &SentenceDraft) -> Result<(), AssessmentError> {
        let registration = product_assessment(draft)?;
        if registration.capability != self { return Err(AssessmentError::UnsupportedLanguage); }
        registration.implementation.admit(draft)
    }
}
