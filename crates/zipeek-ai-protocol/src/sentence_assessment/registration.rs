use super::*;

pub const MANDARIN_ENGLISH: AssessmentRegistration = AssessmentRegistration {
    capability: AssessmentCapability::MandarinEnglish,
    source_language: "cmn",
    explanation_language: "eng",
    translation_language: "eng",
    implementation: &mandarin::Mandarin,
};
static PRODUCT_REGISTRATIONS: [AssessmentRegistration; 1] = [MANDARIN_ENGLISH];
pub fn product_registry() -> AssessmentRegistry<'static> { AssessmentRegistry::new(&PRODUCT_REGISTRATIONS) }
