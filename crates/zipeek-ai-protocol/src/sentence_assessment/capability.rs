use super::*;
use zipeek_core::ModelProvenance;
use zipeek_core::material::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AssessmentCapability {
    MandarinEnglish,
}

#[derive(Clone, Copy)]
pub struct AssessmentRegistration {
    pub capability: AssessmentCapability,
    pub source_language: &'static str,
    pub explanation_language: &'static str,
    pub translation_language: &'static str,
    pub implementation: &'static dyn SentenceLanguageCapability,
}

pub struct AssessmentRegistry<'a> {
    registrations: &'a [AssessmentRegistration],
}

impl<'a> AssessmentRegistry<'a> {
    pub fn new(registrations: &'a [AssessmentRegistration]) -> Self {
        Self { registrations }
    }
    pub fn validate(&self) -> Result<(), AssessmentError> {
        for (position, registration) in self.registrations.iter().enumerate() {
            for code in [
                registration.source_language,
                registration.explanation_language,
                registration.translation_language,
            ] {
                code.parse::<LanguageCode>()
                    .map_err(|_| AssessmentError::UnsupportedLanguage)?;
            }
            if registration.source_language != registration.implementation.language_code() {
                return Err(AssessmentError::UnsupportedLanguage);
            }
            if self.registrations[..position].iter().any(|other| {
                other.source_language == registration.source_language
                    && other.explanation_language == registration.explanation_language
                    && other.translation_language == registration.translation_language
            }) {
                return Err(AssessmentError::AmbiguousCapability);
            }
        }
        Ok(())
    }
    pub fn for_language(
        &self,
        language: &LanguageCode,
    ) -> Result<&'a AssessmentRegistration, AssessmentError> {
        self.unique(
            self.registrations
                .iter()
                .filter(|item| item.source_language == language.as_str()),
        )
    }
    fn unique(
        &self,
        mut registrations: impl Iterator<Item = &'a AssessmentRegistration>,
    ) -> Result<&'a AssessmentRegistration, AssessmentError> {
        let registration = registrations
            .next()
            .ok_or(AssessmentError::UnsupportedLanguage)?;
        if registrations.next().is_some() {
            return Err(AssessmentError::AmbiguousCapability);
        }
        Ok(registration)
    }
    pub fn select(
        &self,
        draft: &SentenceDraft,
        explanation_language: &LanguageCode,
        translation_language: &LanguageCode,
    ) -> Result<&'a AssessmentRegistration, AssessmentError> {
        self.unique(self.registrations.iter().filter(|item| {
            item.source_language == draft.primary_form().language_code().as_str()
                && item.explanation_language == explanation_language.as_str()
                && item.translation_language == translation_language.as_str()
        }))
    }
}

impl AssessmentRegistration {
    pub fn prepare<'a>(
        &self,
        draft: &'a SentenceDraft,
        registry: &'a DictionaryWritingProfile,
        revision: Revision,
        provenance: Option<ModelProvenance>,
    ) -> Result<SentenceAssessmentRequest<'a>, AssessmentError> {
        if self.source_language != draft.primary_form().language_code().as_str()
            || self.source_language != self.implementation.language_code()
        {
            return Err(AssessmentError::UnsupportedLanguage);
        }
        registry
            .validate_draft(draft)
            .map_err(|_| AssessmentError::InvalidDraft)?;
        self.implementation.admit(draft)?;
        let mut request =
            self.implementation
                .request(draft, registry, revision, provenance.clone())?;
        request.capability = self.implementation;
        if request.draft != draft
            || request.registry != registry
            || request.sentence_revision != revision
            || request.provenance != provenance
        {
            return Err(AssessmentError::InvalidDraft);
        }
        if request.explanation_language.as_str() != self.explanation_language
            || request.translation_languages.len() != 1
            || request.translation_languages[0].as_str() != self.translation_language
        {
            return Err(AssessmentError::UnsupportedLanguage);
        }
        request.validate()?;
        Ok(request)
    }
}
