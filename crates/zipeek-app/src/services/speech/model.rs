use super::error::SpeechError;

pub(super) enum SpeechOperation {
    Capabilities,
    Tts,
    Stt,
}

impl SpeechOperation {
    pub(super) fn parse(value: &str) -> Result<Self, SpeechError> {
        match value {
            "capabilities" => Ok(Self::Capabilities),
            "tts" => Ok(Self::Tts),
            "stt" => Ok(Self::Stt),
            _ => Err(SpeechError::UnsupportedOperation),
        }
    }

    pub(super) fn method(&self) -> &'static str {
        match self {
            Self::Capabilities => "GET",
            Self::Tts | Self::Stt => "POST",
        }
    }

    pub(super) fn path(&self) -> &'static str {
        match self {
            Self::Capabilities => "/v1/capabilities",
            Self::Tts => "/v1/tts",
            Self::Stt => "/v1/stt",
        }
    }

    pub(super) fn request_content_type(&self) -> &'static str {
        match self {
            Self::Capabilities => "text/plain",
            Self::Tts => "text/plain; charset=utf-8",
            Self::Stt => "audio/wav",
        }
    }

    pub(super) fn response_content_type(&self) -> &'static str {
        match self {
            Self::Tts => "audio/wav",
            Self::Capabilities | Self::Stt => "text/plain",
        }
    }

    pub(super) fn max_input_bytes(&self) -> usize {
        match self {
            Self::Capabilities => 0,
            Self::Tts => 4096,
            Self::Stt => 960_044,
        }
    }

    pub(super) fn audio_response(&self) -> bool {
        matches!(self, Self::Tts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        assert!(SpeechOperation::parse("untrusted").is_err());
    }
}
