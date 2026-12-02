use serde::{Deserialize, Serialize};
use thiserror::Error;
use crate::services::practice_generated::models::GeneratedInstanceError;

#[derive(Debug, Error)]
pub(crate) enum GenerationError {
    #[error("No generator is registered for this exercise")]
    UnsupportedExercise,

    #[error("Select an AI model in Settings before preparing this exercise")]
    MissingModel,

    #[error("{0}")]
    Workflow(String),

    #[error("Generated content failed validation: {0}")]
    InvalidOutput(#[from] GeneratedInstanceError),

    #[error("{0}")]
    Diagnosed(Box<GenerationFailure>),

    #[error("Could not serialize generated exercise: {0}")]
    Serialization(#[from] serde_json::Error),
}

const MAX_RESPONSE_BYTES: usize = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum GenerationStage {
    Preparation,
    Request,
    ContentValidation,
    ImageGeneration,
    Serialization,
}

impl GenerationStage {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Preparation => "Preparation",
            Self::Request => "AI request",
            Self::ContentValidation => "Content validation",
            Self::ImageGeneration => "Image generation",
            Self::Serialization => "Serialization",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GenerationFailure {
    pub message: String,
    pub stage: GenerationStage,
    pub model: Option<String>,
    pub elapsed_ms: Option<u64>,
    pub response: Option<String>,
    pub response_truncated: bool,
}

fn bounded(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) { end -= 1; }
    text[..end].to_owned()
}

impl From<String> for GenerationFailure {
    fn from(message: String) -> Self {
        Self { message: bounded(message.trim(), 512), stage: GenerationStage::Preparation,
            model: None, elapsed_ms: None, response: None, response_truncated: false }
    }
}

impl std::fmt::Display for GenerationFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.message) }
}

impl GenerationFailure {
    pub(crate) fn valid(&self) -> bool {
        !self.message.trim().is_empty() && self.message.len() <= 512
            && self.model.as_ref().is_none_or(|model| model.len() <= 256)
            && self.response.as_ref().is_none_or(|response| response.len() <= MAX_RESPONSE_BYTES)
            && (!self.response_truncated || self.response.is_some())
    }

    pub(crate) fn clear_response(&mut self) {
        self.response = None;
        self.response_truncated = false;
    }
}

impl GenerationError {
    pub(crate) fn into_failure(self) -> GenerationFailure {
        match self {
            Self::Diagnosed(failure) => *failure,
            other => other.to_string().into(),
        }
    }
}

pub(super) struct GenerationTrace {
    stage: GenerationStage,
    model: String,
    started_ms: i64,
    response: Option<String>,
    response_truncated: bool,
    secret: String,
}

impl GenerationTrace {
    pub(super) fn new(model: String, secret: String) -> Self {
        Self { stage: GenerationStage::Preparation, model, started_ms: chrono::Utc::now().timestamp_millis(),
            response: None, response_truncated: false, secret }
    }

    pub(super) fn requesting(&mut self) {
        self.stage = GenerationStage::Request;
        self.response = None;
        self.response_truncated = false;
    }

    fn redact(&self, text: &str) -> String {
        if self.secret.is_empty() { text.to_owned() } else { text.replace(self.secret.as_str(), "[redacted]") }
    }

    pub(super) fn received(&mut self, text: &str) {
        self.stage = GenerationStage::ContentValidation;
        let text = self.redact(text);
        self.response_truncated = text.len() > MAX_RESPONSE_BYTES;
        self.response = Some(bounded(&text, MAX_RESPONSE_BYTES));
    }

    pub(super) fn image_generation(&mut self) { self.stage = GenerationStage::ImageGeneration; }

    pub(super) fn failure(self, error: GenerationError) -> GenerationFailure {
        let stage = match &error {
            GenerationError::Serialization(_) => GenerationStage::Serialization,
            GenerationError::InvalidOutput(_) => GenerationStage::ContentValidation,
            _ => self.stage,
        };
        let mut message = bounded(self.redact(&error.to_string()).trim(), 512);
        if message.is_empty() { message = "Preparation failed without a diagnostic".to_owned(); }
        let model = bounded(&self.redact(&self.model), 256);
        GenerationFailure { message, stage, model: (!model.is_empty()).then_some(model),
            elapsed_ms: Some(chrono::Utc::now().timestamp_millis().saturating_sub(self.started_ms).max(0) as u64),
            response: self.response, response_truncated: self.response_truncated }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utf8_diagnostic_limits_and_redaction() {
        assert_eq!(bounded("中文", 4), "中");
        assert!(!GenerationFailure::from(String::new()).valid());
        let mut trace = GenerationTrace::new("local".into(), "test-secret".into());
        trace.requesting();
        trace.received(&format!("test-secret{}", "字".repeat(12_000)));
        let failure = trace.failure(GenerationError::Workflow("test-secret".into()));
        assert!(failure.valid());
        assert!(failure.response_truncated);
        assert_eq!(failure.message, "[redacted]");
        assert!(!failure.response.unwrap().contains("test-secret"));
    }
}
