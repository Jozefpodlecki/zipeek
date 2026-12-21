use super::*;

pub const MANDARIN_ENGLISH: AssessmentRegistration = AssessmentRegistration {
    capability: AssessmentCapability::MandarinEnglish,
    source_language: "cmn",
    explanation_language: "eng",
    translation_language: "eng",
    implementation: &mandarin::Mandarin,
};
