mod mandarin;
mod capability;
mod registration;
pub use capability::*;
pub use registration::*;
mod schema;

use serde::Deserialize;
use serde_json::Value;
use zipeek_core::material::*;
use zipeek_core::ModelProvenance;

pub use schema::json_schema;

pub fn schema_for(request: &SentenceAssessmentRequest<'_>) -> Value {
    let mut schema = json_schema();
    schema["properties"]["explanation"]["properties"]["language_code"]["enum"] = serde_json::json!([request.explanation_language]);
    let analysis = &mut schema["properties"]["analysis"]["anyOf"][0];
    if request.translation_languages.is_empty() {
        analysis["properties"]["translations"]["maxItems"] = serde_json::json!(0);
    } else {
        analysis["properties"]["translations"]["items"]["properties"]["language_code"]["enum"] = serde_json::json!(request.translation_languages);
    }
    analysis["properties"]["translations"]["items"]["properties"]["kind"]["enum"] = serde_json::json!(["natural", "literal"]);
    if request.pronunciation_notations.is_empty() {
        analysis["properties"]["pronunciations"]["maxItems"] = serde_json::json!(0);
        analysis["properties"]["vocabulary"]["items"]["properties"]["pronunciation"] = serde_json::json!({"type":"null"});
    } else {
        analysis["properties"]["pronunciations"]["items"]["properties"]["transcription"]["properties"]["notation_code"]["enum"] = serde_json::json!(request.pronunciation_notations);
        analysis["properties"]["vocabulary"]["items"]["properties"]["pronunciation"]["anyOf"][0]["properties"]["notation_code"]["enum"] = serde_json::json!(request.pronunciation_notations);
    }
    let frameworks = request.registry.proficiency_frameworks.iter().filter(|item| request.proficiency_frameworks.contains(&item.code)).map(|item| serde_json::json!({
        "type":"object", "additionalProperties":false,"required":["framework_code","level_code"],"properties":{
            "framework_code":{"type":"string","enum":[item.code]},"level_code":{"type":"string","enum":item.levels.iter().map(|level| &level.code).collect::<Vec<_>>()}
        }
    })).collect::<Vec<_>>();
    if frameworks.is_empty() { analysis["properties"]["proficiency"]["maxItems"] = serde_json::json!(0); }
    else { analysis["properties"]["proficiency"]["items"] = serde_json::json!({"anyOf":frameworks}); }
    schema
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Verdict { Natural, Acceptable, NeedsContext, NeedsCorrection, Invalid }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SentenceAssessment {
    Accepted(Box<ValidatedSentence>),
    NeedsContext { explanation: String },
    NeedsCorrection { explanation: String, suggested_revision: SentenceDraft },
    Invalid { explanation: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssessmentError {
    ResponseTooLarge, UnsupportedLanguage, AmbiguousCapability, InvalidDraft, InvalidJson(String), SourceMismatch,
    ContextMismatch, InvalidExplanation, InvalidVerdictPayload, InvalidPinyin, InvalidRevision, InvalidAnalysis(String),
}

pub struct SentenceAssessmentRequest<'a> {
    pub capability: &'static dyn SentenceLanguageCapability,
    pub draft: &'a SentenceDraft,
    pub registry: &'a DictionaryWritingProfile,
    pub sentence_revision: Revision,
    pub explanation_language: LanguageCode,
    pub translation_languages: Vec<LanguageCode>,
    pub pronunciation_notations: Vec<NotationCode>,
    pub proficiency_frameworks: Vec<ProficiencyFrameworkCode>,
    pub provenance: Option<ModelProvenance>,
    pub methodology: &'static str,
}

pub trait SentenceLanguageCapability: Sync {
    fn language_code(&self) -> &'static str;
    fn request<'a>(&self, draft: &'a SentenceDraft, registry: &'a DictionaryWritingProfile, revision: Revision, provenance: Option<ModelProvenance>) -> Result<SentenceAssessmentRequest<'a>, AssessmentError>;
    fn admit(&self, draft: &SentenceDraft) -> Result<(), AssessmentError>;
    fn messages(&self, request: &SentenceAssessmentRequest<'_>) -> Vec<Value>;
    fn validate(&self, analysis: &SentenceAnalysis, draft: &SentenceDraft) -> Result<(), AssessmentError>;
}

impl SentenceAssessmentRequest<'_> {
    pub fn validate(&self) -> Result<(), AssessmentError> {
        if self.capability.language_code() != self.draft.primary_form().language_code().as_str() {
            return Err(AssessmentError::UnsupportedLanguage);
        }
        self.registry.validate_draft(self.draft).map_err(|_| AssessmentError::InvalidDraft)?;
        self.capability.admit(self.draft)?;
        if self.pronunciation_notations.iter().any(|code| !self.registry.notations.iter().any(|item| &item.code == code))
            || self.proficiency_frameworks.iter().any(|code| !self.registry.proficiency_frameworks.iter().any(|item| &item.code == code))
        {
            return Err(AssessmentError::InvalidDraft);
        }
        Ok(())
    }
}

pub fn messages(request: &SentenceAssessmentRequest<'_>) -> Result<Vec<Value>, AssessmentError> {
    request.validate()?;
    Ok(request.capability.messages(request))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireAssessment {
    forms: Vec<WrittenForm>,
    intended_meaning: Option<String>,
    verdict: Verdict,
    explanation: LocalizedText,
    suggested_revision: Option<SentenceDraft>,
    analysis: Option<SentenceAnalysis>,
}

pub fn parse(raw: &str, request: &SentenceAssessmentRequest<'_>) -> Result<SentenceAssessment, AssessmentError> {
    request.validate()?;
    if raw.len() > 80_000 { return Err(AssessmentError::ResponseTooLarge); }
    let response: WireAssessment = serde_json::from_str(raw).map_err(|error| AssessmentError::InvalidJson(error.to_string()))?;
    if response.forms != request.draft.forms() { return Err(AssessmentError::SourceMismatch); }
    if response.intended_meaning.as_deref() != request.draft.intended_meaning() { return Err(AssessmentError::ContextMismatch); }
    if response.explanation.language_code != request.explanation_language || !meaningful(&response.explanation.text, 600) { return Err(AssessmentError::InvalidExplanation); }
    match response.verdict {
        Verdict::Natural | Verdict::Acceptable => {
            if response.suggested_revision.is_some() { return Err(AssessmentError::InvalidVerdictPayload); }
            let analysis = response.analysis.ok_or(AssessmentError::InvalidVerdictPayload)?;
            if analysis.vocabulary.iter().any(|item| item.lexical_reference.is_some()) {
                return Err(AssessmentError::InvalidAnalysis("AI must not invent canonical lexical references".into()));
            }
            request.registry.validate_analysis(&analysis).map_err(|error| AssessmentError::InvalidAnalysis(error.into()))?;
            if analysis.translations.iter().any(|item| !request.translation_languages.contains(&item.language_code) || item.kind == TranslationKind::Intended)
                || analysis.pronunciations.iter().any(|item| !request.pronunciation_notations.contains(&item.transcription.notation_code))
                || analysis.vocabulary.iter().any(|item| item.pronunciation.as_ref().is_some_and(|value| !request.pronunciation_notations.contains(&value.notation_code)))
                || analysis.proficiency.iter().any(|item| !request.proficiency_frameworks.contains(&item.framework_code)) {
                return Err(AssessmentError::InvalidAnalysis("Response exceeded requested language/notation/framework capabilities".into()));
            }
            if analysis.vocabulary.iter().any(|item| item.meaning.as_ref().is_some_and(|meaning| meaning.language_code != request.explanation_language)) || analysis.grammar.iter().any(|item| item.explanation.language_code != request.explanation_language) {
                return Err(AssessmentError::InvalidAnalysis("Response used an unrequested explanation language".into()));
            }
            request.capability.validate(&analysis, request.draft)?;
            let assessment = LinguisticAssessment {
                sentence_revision: request.sentence_revision,
                acceptability: Some(if response.verdict == Verdict::Natural { Acceptability::Natural } else { Acceptability::Acceptable }),
                explanation: response.explanation,
                provenance: request.provenance.clone(),
                methodology: Some(request.methodology.to_owned()),
                analysis,
            };
            let content = ValidatedSentence::new(request.draft.clone(), Some(assessment)).map_err(|error| AssessmentError::InvalidAnalysis(format!("{error:?}")))?;
            Ok(SentenceAssessment::Accepted(Box::new(content)))
        }
        Verdict::NeedsCorrection => {
            if response.analysis.is_some() { return Err(AssessmentError::InvalidVerdictPayload); }
            let revision = response.suggested_revision.ok_or(AssessmentError::InvalidRevision)?;
            if revision == *request.draft || revision.primary_form().language_code() != request.draft.primary_form().language_code()
                || revision.primary_form().orthography_code() != request.draft.primary_form().orthography_code()
                || revision.intended_meaning() != request.draft.intended_meaning() { return Err(AssessmentError::InvalidRevision); }
            request.registry.validate_draft(&revision).map_err(|_| AssessmentError::InvalidRevision)?;
            request.capability.admit(&revision)?;
            Ok(SentenceAssessment::NeedsCorrection { explanation: response.explanation.text, suggested_revision: revision })
        }
        Verdict::NeedsContext | Verdict::Invalid => {
            if response.analysis.is_some() || response.suggested_revision.is_some() { return Err(AssessmentError::InvalidVerdictPayload); }
            if response.verdict == Verdict::NeedsContext { Ok(SentenceAssessment::NeedsContext { explanation: response.explanation.text }) }
            else { Ok(SentenceAssessment::Invalid { explanation: response.explanation.text }) }
        }
    }
}

#[cfg(test)]
mod tests;
