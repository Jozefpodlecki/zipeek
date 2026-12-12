use super::error::SpeechError;
use crate::services::native_http::Method;

pub(super) enum SpeechOperation {
    Capabilities,
    Tts,
    Stt,
    Analyze,
    TtsCache,
}

impl SpeechOperation {
    pub fn parse(value: &str) -> Result<Self, SpeechError> {
        match value {
            "capabilities" => Ok(Self::Capabilities),
            "tts" => Ok(Self::Tts),
            "stt" => Ok(Self::Stt),
            "analyze" => Ok(Self::Analyze),
            "tts-cache" => Ok(Self::TtsCache),
            _ => Err(SpeechError::UnsupportedOperation),
        }
    }

    pub fn method(&self) -> Method {
        match self {
            Self::Capabilities => Method::Get,
            Self::Tts | Self::Stt | Self::Analyze | Self::TtsCache => Method::Post,
        }
    }

    pub fn path(&self) -> &'static str {
        match self {
            Self::Capabilities => "/v1/capabilities",
            Self::Tts => "/v1/tts",
            Self::Stt => "/v1/stt",
            Self::Analyze => "/v1/acoustic-analysis",
            Self::TtsCache => "/v1/tts-cache",
        }
    }

    pub fn request_content_type(&self) -> &'static str {
        match self {
            Self::Capabilities => "text/plain",
            Self::Tts => "text/plain; charset=utf-8",
            Self::Stt | Self::Analyze => "audio/wav",
            Self::TtsCache => "application/octet-stream",
        }
    }

    pub fn response_content_type(&self) -> &'static str {
        match self {
            Self::Tts => "audio/wav",
            Self::Capabilities | Self::Stt => "text/plain",
            Self::Analyze | Self::TtsCache => "application/octet-stream",
        }
    }

    pub fn max_input_bytes(&self) -> usize {
        match self {
            Self::Capabilities => 0,
            Self::Tts => 4096,
            Self::Stt | Self::Analyze => 960_044,
            Self::TtsCache => 32,
        }
    }

    pub fn max_response_bytes(&self) -> usize {
        match self {
            Self::Capabilities | Self::Stt => 4096,
            Self::Tts => 8 * 1024 * 1024,
            Self::Analyze | Self::TtsCache => 16_384,
        }
    }

    pub fn audio_response(&self) -> bool {
        matches!(self, Self::Tts)
    }
}

#[cfg(test)]
mod tests {
    use super::{Method, SpeechOperation};

    #[test]
    fn speech_operations_have_bounded_and_distinct_contracts() {
        let tts = SpeechOperation::parse("tts").unwrap();
        assert_eq!(tts.path(), "/v1/tts");
        assert_eq!(tts.max_input_bytes(), 4096);
        assert_eq!(tts.response_content_type(), "audio/wav");
        assert_eq!(
            SpeechOperation::parse("stt")
                .unwrap()
                .request_content_type(),
            "audio/wav"
        );
        let analyze = SpeechOperation::parse("analyze").unwrap();
        assert_eq!(analyze.path(), "/v1/acoustic-analysis");
        assert_eq!(analyze.request_content_type(), "audio/wav");
        assert_eq!(analyze.response_content_type(), "application/octet-stream");
        assert_eq!(analyze.max_response_bytes(), 16_384);
        assert_eq!(analyze.max_input_bytes(), 960_044);
        assert!(!analyze.audio_response());
        let cache = SpeechOperation::parse("tts-cache").unwrap();
        assert_eq!(cache.path(), "/v1/tts-cache");
        assert_eq!(cache.method(), Method::Post);
        assert_eq!(cache.request_content_type(), "application/octet-stream");
        assert_eq!(cache.max_input_bytes(), 32);
        assert_eq!(cache.max_response_bytes(), 16_384);
        assert!(!cache.audio_response());
        assert!(SpeechOperation::parse("untrusted").is_err());
    }
}
