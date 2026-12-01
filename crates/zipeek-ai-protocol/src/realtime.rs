use serde::{Deserialize, Serialize};

pub const MAX_REALTIME_FRAME_BYTES: usize = 16 * 1024;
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
}

impl RealtimeGenerationRequest {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.messages.is_empty() || self.messages.len() > MAX_MESSAGES {
            return Err("Realtime conversation must contain between 1 and 32 messages");
        }
        if self.messages.iter().any(|message| {
            message.content.trim().is_empty()
                || message.content.len() > MAX_MESSAGE_BYTES
                || message
                    .content
                    .chars()
                    .any(|character| character.is_control() && character != '\n')
        }) {
            return Err("Invalid realtime conversation message");
        }
        if self
            .max_output_tokens
            .is_some_and(|value| value == 0 || value > 4096)
        {
            return Err("Invalid realtime output token budget");
        }
        if self
            .temperature
            .is_some_and(|value| !value.is_finite() || !(0.0..=2.0).contains(&value))
        {
            return Err("Invalid realtime temperature");
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ClientFrame {
    Start {
        request_id: String,
        request: RealtimeGenerationRequest,
    },
    Cancel {
        request_id: String,
    },
    Ping {
        request_id: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum ServerFrame {
    Started { request_id: String },
    Delta { request_id: String, text: String },
    Completed { request_id: String },
    Cancelled { request_id: String },
    Failed { request_id: String, message: String },
    Pong { request_id: String },
}

impl ClientFrame {
    pub fn parse(raw: &str) -> Result<Self, &'static str> {
        if raw.len() > MAX_REALTIME_FRAME_BYTES {
            return Err("Realtime request frame exceeds size limit");
        }
        let frame: Self =
            serde_json::from_str(raw).map_err(|_| "Invalid realtime request frame")?;
        let id = match &frame {
            Self::Start { request_id, .. }
            | Self::Cancel { request_id }
            | Self::Ping { request_id } => request_id,
        };
        if id.is_empty()
            || id.len() > 64
            || !id.is_ascii()
            || !id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err("Invalid realtime request identifier");
        }
        if let Self::Start { request, .. } = &frame {
            request.validate()?;
        }
        Ok(frame)
    }

    pub fn encode(&self) -> Result<String, &'static str> {
        let json = serde_json::to_string(self).map_err(|_| "Could not encode realtime request")?;
        Self::parse(&json)?;
        Ok(json)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request() -> RealtimeGenerationRequest {
        RealtimeGenerationRequest {
            messages: vec![RealtimeMessage {
                role: RealtimeRole::User,
                content: "你好".into(),
            }],
            format: RealtimeFormat::ConversationPractice,
            max_output_tokens: Some(256),
            temperature: Some(0.4),
        }
    }

    #[test]
    fn validates_conversation_and_strict_frames() {
        let start = ClientFrame::Start {
            request_id: "req_1".into(),
            request: request(),
        };
        assert_eq!(ClientFrame::parse(&start.encode().unwrap()), Ok(start));
        assert!(ClientFrame::parse(r#"{"type":"ping","request_id":"../x"}"#).is_err());
        assert!(ClientFrame::parse(r#"{"type":"ping","request_id":"ok","extra":1}"#).is_err());
        assert!(
            ClientFrame::parse(r#"{"type":"start","request_id":"r","request":{"messages":[]}}"#)
                .is_err()
        );
        let mut invalid = request();
        invalid.temperature = Some(f32::NAN);
        assert!(invalid.validate().is_err());
        invalid = request();
        invalid.messages[0].content.clear();
        assert!(invalid.validate().is_err());
    }

    #[test]
    fn server_frames_round_trip_with_request_ids() {
        let response = ServerFrame::Delta {
            request_id: "r1".into(),
            text: "你好".into(),
        };
        let encoded = serde_json::to_string(&response).unwrap();
        assert_eq!(
            serde_json::from_str::<ServerFrame>(&encoded).unwrap(),
            response
        );
    }
}
