use super::error::SpeechError;
use crate::services::native_http::Method;

pub(super) enum SpeechOperation {
    Capabilities,
    Tts,
    TtsTest,
    TtsRegenerate,
    TtsExpressive,
    TtsExpressiveTest,
    Stt,
    Analyze,
    AssessPronunciation,
    TtsCache,
    TtsCacheAudio,
    TtsCachePage,
    TtsCacheDirectory,
}

impl SpeechOperation {
    pub fn parse(value: &str) -> Result<Self, SpeechError> {
        match value {
            "capabilities" => Ok(Self::Capabilities),
            "tts" => Ok(Self::Tts),
            "tts-test" => Ok(Self::TtsTest),
            "tts-regenerate" => Ok(Self::TtsRegenerate),
            "tts-expressive" => Ok(Self::TtsExpressive),
            "tts-expressive-test" => Ok(Self::TtsExpressiveTest),
            "stt" => Ok(Self::Stt),
            "analyze" => Ok(Self::Analyze),
            "assess-pronunciation" => Ok(Self::AssessPronunciation),
            "tts-cache" => Ok(Self::TtsCache),
            "tts-cache-audio" => Ok(Self::TtsCacheAudio),
            "tts-cache-page" => Ok(Self::TtsCachePage),
            "tts-cache-directory" => Ok(Self::TtsCacheDirectory),
            _ => Err(SpeechError::UnsupportedOperation),
        }
    }

    pub fn method(&self) -> Method {
        match self {
            Self::Capabilities | Self::TtsCacheDirectory => Method::Get,
            Self::Tts
            | Self::TtsRegenerate
            | Self::TtsTest
            | Self::TtsExpressive
            | Self::TtsExpressiveTest
            | Self::Stt
            | Self::Analyze
            | Self::AssessPronunciation
            | Self::TtsCache
            | Self::TtsCacheAudio
            | Self::TtsCachePage => Method::Post,
        }
    }

    pub fn path(&self) -> &'static str {
        match self {
            Self::Capabilities => "/v1/capabilities",
            Self::Tts => "/v1/tts",
            Self::TtsTest => "/v1/tts/test",
            Self::TtsRegenerate => "/v1/tts/regenerate",
            Self::TtsExpressive => "/v1/tts/expressive",
            Self::TtsExpressiveTest => "/v1/tts/expressive/test",
            Self::Stt => "/v1/stt",
            Self::Analyze => "/v1/acoustic-analysis",
            Self::AssessPronunciation => "/v1/pronunciation-assessment",
            Self::TtsCache => "/v1/tts-cache",
            Self::TtsCacheAudio => "/v1/tts-cache/audio",
            Self::TtsCachePage => "/v1/tts-cache/page",
            Self::TtsCacheDirectory => "/v1/tts-cache/directory",
        }
    }

    pub fn request_content_type(&self) -> &'static str {
        match self {
            Self::Capabilities | Self::TtsCacheDirectory => "text/plain",
            Self::Tts
            | Self::TtsRegenerate
            | Self::TtsTest
            | Self::TtsExpressive
            | Self::TtsExpressiveTest => "text/plain; charset=utf-8",
            Self::Stt | Self::Analyze => "audio/wav",
            Self::AssessPronunciation
            | Self::TtsCache
            | Self::TtsCacheAudio
            | Self::TtsCachePage => "application/octet-stream",
        }
    }

    pub fn response_content_type(&self) -> &'static str {
        match self {
            Self::Tts
            | Self::TtsRegenerate
            | Self::TtsTest
            | Self::TtsExpressive
            | Self::TtsExpressiveTest
            | Self::TtsCacheAudio => "audio/wav",
            Self::Capabilities | Self::Stt | Self::TtsCacheDirectory => "text/plain",
            Self::AssessPronunciation | Self::Analyze | Self::TtsCache | Self::TtsCachePage => {
                "application/octet-stream"
            }
        }
    }

    pub fn max_input_bytes(&self) -> usize {
        match self {
            Self::Capabilities | Self::TtsCacheDirectory => 0,
            Self::Tts
            | Self::TtsRegenerate
            | Self::TtsTest
            | Self::TtsExpressive
            | Self::TtsExpressiveTest => 4096,
            Self::Stt | Self::Analyze => 960_044,
            Self::AssessPronunciation => 2 * 1024 * 1024,
            Self::TtsCache => 32,
            Self::TtsCacheAudio => 64,
            Self::TtsCachePage => 1024,
        }
    }

    pub fn max_response_bytes(&self) -> usize {
        match self {
            Self::Capabilities | Self::Stt => 4096,
            Self::Tts
            | Self::TtsRegenerate
            | Self::TtsTest
            | Self::TtsExpressive
            | Self::TtsExpressiveTest
            | Self::TtsCacheAudio => 8 * 1024 * 1024,
            Self::Analyze | Self::AssessPronunciation => 16_384,
            Self::TtsCache | Self::TtsCachePage => 65_536,
            Self::TtsCacheDirectory => 8192,
        }
    }

    pub fn audio_response(&self) -> bool {
        matches!(
            self,
            Self::Tts
                | Self::TtsRegenerate
                | Self::TtsTest
                | Self::TtsExpressive
                | Self::TtsExpressiveTest
                | Self::TtsCacheAudio
        )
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
        assert_eq!(cache.max_response_bytes(), 65_536);
        assert!(!cache.audio_response());
        let page = SpeechOperation::parse("tts-cache-page").unwrap();
        assert_eq!(page.path(), "/v1/tts-cache/page");
        assert_eq!(page.method(), Method::Post);
        assert_eq!(page.max_input_bytes(), 1024);
        let directory = SpeechOperation::parse("tts-cache-directory").unwrap();
        assert_eq!(directory.path(), "/v1/tts-cache/directory");
        assert_eq!(directory.method(), Method::Get);
        assert_eq!(directory.max_input_bytes(), 0);
        assert!(SpeechOperation::parse("untrusted").is_err());
    }
}
