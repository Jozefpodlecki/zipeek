use serde::{Deserialize, Serialize};
use super::RealtimeProtocolError;

const MAX_MESSAGES: usize = 32;
const MAX_MESSAGE_BYTES: usize = 8 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RealtimeRole {
    System,
    User,
    Assistant,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealtimeMessage {
    pub role: RealtimeRole,
    pub content: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RealtimeFormat {
    #[default]
    Text,
    SentencePair,
    TranslationEvaluation,
    ConversationPractice,
    StoryBuilder,
    ReadingComprehension,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RealtimeReasoningMode {
    #[default]
    Auto,
    Disabled,
    Enabled,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealtimeGenerationRequest {
    pub messages: Vec<RealtimeMessage>,
    #[serde(default)]
    pub format: RealtimeFormat,
    #[serde(default)]
    pub max_output_tokens: Option<u32>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub reasoning: RealtimeReasoningMode,
}

impl RealtimeGenerationRequest {
    pub fn validate(&self) -> Result<(), RealtimeProtocolError> {
        if self.messages.is_empty() || self.messages.len() > MAX_MESSAGES {
            return Err(RealtimeProtocolError::InvalidMessageCount);
        }
        if self.messages.iter().any(|message| {
            message.content.trim().is_empty()
                || message.content.len() > MAX_MESSAGE_BYTES
                || message
                    .content
                    .chars()
                    .any(|character| character.is_control() && character != '\n')
        }) {
            return Err(RealtimeProtocolError::InvalidMessage);
        }
        if self
            .max_output_tokens
            .is_some_and(|value| value == 0 || value > 4096)
        {
            return Err(RealtimeProtocolError::InvalidTokenBudget);
        }
        if self
            .temperature
            .is_some_and(|value| !value.is_finite() || !(0.0..=2.0).contains(&value))
        {
            return Err(RealtimeProtocolError::InvalidTemperature);
        }
        Ok(())
    }
}

