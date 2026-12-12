use super::GeneratedInstanceError;
use crate::preferences::MAX_GENERATION_RETRIES;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Error as SerdeJsonError;
use std::fmt::{Display, Formatter, Result as FmtResult};
use thiserror::Error;
use zipeek_ai_protocol::failure::AiFailureClass;

#[derive(Debug, Error)]
pub enum GenerationError {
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
    Serialization(#[from] SerdeJsonError),
}

const MAX_RESPONSE_BYTES: usize = 32 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum GenerationStage {
    Preparation,
    Request,
    ContentValidation,
    ImageGeneration,
    Serialization,
    ModelResponseValidation,
}

impl GenerationStage {
    pub fn label(self) -> &'static str {
        match self {
            Self::Preparation => "Preparation",
            Self::Request => "AI request",
            Self::ContentValidation => "Content validation",
            Self::ImageGeneration => "Image generation",
            Self::Serialization => "Serialization",
            Self::ModelResponseValidation => "Model response validation",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationAttemptSummary {
    pub message: String,
    pub stage: GenerationStage,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GenerationFailure {
    pub message: String,
    pub stage: GenerationStage,
    pub model: Option<String>,
    pub elapsed_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preparation_context: Option<String>,
    pub response: Option<String>,
    pub response_truncated: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub previous_attempts: Vec<GenerationAttemptSummary>,
}

fn bounded(text: &str, max: usize) -> String {
    let mut end = text.len().min(max);
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

impl From<String> for GenerationFailure {
    fn from(message: String) -> Self {
        Self {
            message: bounded(message.trim(), 512),
            stage: GenerationStage::Preparation,
            model: None,
            elapsed_ms: None,
            preparation_context: None,
            response: None,
            response_truncated: false,
            previous_attempts: Vec::new(),
        }
    }
}

impl Display for GenerationFailure {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.write_str(&self.message)
    }
}

impl GenerationFailure {
    pub fn valid(&self) -> bool {
        !self.message.trim().is_empty()
            && self.message.len() <= 512
            && self.model.as_ref().is_none_or(|model| model.len() <= 256)
            && self
                .response
                .as_ref()
                .is_none_or(|response| response.len() <= MAX_RESPONSE_BYTES)
            && self
                .preparation_context
                .as_ref()
                .is_none_or(|context| context.len() <= 4096)
            && (!self.response_truncated || self.response.is_some())
            && self.previous_attempts.len() <= usize::from(MAX_GENERATION_RETRIES)
            && self
                .previous_attempts
                .iter()
                .all(|attempt| !attempt.message.trim().is_empty() && attempt.message.len() <= 512)
    }

    pub fn clear_response(&mut self) {
        self.preparation_context = None;
        self.response = None;
        self.response_truncated = false;
    }
}

impl GenerationError {
    pub fn into_failure(self) -> GenerationFailure {
        match self {
            Self::Diagnosed(failure) => *failure,
            other => other.to_string().into(),
        }
    }
}

pub struct GenerationTrace {
    stage: GenerationStage,
    model: String,
    started_ms: i64,
    preparation_context: Option<String>,
    response: Option<String>,
    response_truncated: bool,
    secret: String,
    previous_attempts: Vec<GenerationAttemptSummary>,
}

impl GenerationTrace {
    pub fn new(model: String, secret: String) -> Self {
        Self {
            stage: GenerationStage::Preparation,
            model,
            started_ms: Utc::now().timestamp_millis(),
            preparation_context: None,
            response: None,
            response_truncated: false,
            secret,
            previous_attempts: Vec::new(),
        }
    }

    pub fn describe_preparation(&mut self, context: &str) {
        self.preparation_context = Some(bounded(&self.redact(context), 4096));
    }

    pub fn requesting(&mut self) {
        self.stage = GenerationStage::Request;
        self.response = None;
        self.response_truncated = false;
    }

    pub fn request_failed(&mut self, class: AiFailureClass) {
        if class == AiFailureClass::InvalidResponse {
            self.stage = GenerationStage::ModelResponseValidation;
        }
    }

    fn redact(&self, text: &str) -> String {
        if self.secret.is_empty() {
            text.to_owned()
        } else {
            text.replace(self.secret.as_str(), "[redacted]")
        }
    }

    pub fn received(&mut self, text: &str) {
        self.stage = GenerationStage::ContentValidation;
        let text = self.redact(text);
        self.response_truncated = text.len() > MAX_RESPONSE_BYTES;
        self.response = Some(bounded(&text, MAX_RESPONSE_BYTES));
    }

    pub fn record_retry(&mut self, message: &str) {
        if self.previous_attempts.len() < usize::from(MAX_GENERATION_RETRIES) {
            self.previous_attempts.push(GenerationAttemptSummary {
                message: bounded(&self.redact(message), 512),
                stage: self.stage,
            });
        }
    }

    pub fn preparing(&mut self) {
        self.stage = GenerationStage::Preparation;
    }

    pub fn image_generation(&mut self) {
        self.stage = GenerationStage::ImageGeneration;
    }

    pub fn failure(self, error: GenerationError) -> GenerationFailure {
        let stage = match &error {
            GenerationError::Serialization(_) => GenerationStage::Serialization,
            GenerationError::InvalidOutput(_) => GenerationStage::ContentValidation,
            _ => self.stage,
        };
        let mut message = bounded(self.redact(&error.to_string()).trim(), 512);
        if message.is_empty() {
            message = "Preparation failed without a diagnostic".to_owned();
        }
        let model = bounded(&self.redact(&self.model), 256);
        GenerationFailure {
            message,
            stage,
            model: (!model.is_empty()).then_some(model),
            elapsed_ms: Some(
                Utc::now()
                    .timestamp_millis()
                    .saturating_sub(self.started_ms)
                    .max(0) as u64,
            ),
            preparation_context: self.preparation_context,
            response: self.response,
            response_truncated: self.response_truncated,
            previous_attempts: self.previous_attempts,
        }
    }
}
