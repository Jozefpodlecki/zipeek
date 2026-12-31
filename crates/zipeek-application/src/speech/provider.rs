use fmt::Result as FmtResult;
use serde::{Deserialize, Serialize};
use std::{
    error::Error,
    fmt::{self, Display, Formatter},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TtsProvider {
    #[default]
    Automatic,
    Browser,
    Local,
    Recorded,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SttProvider {
    #[default]
    Browser,
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechProvider {
    Browser,
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechOperation {
    Playback,
    Waveform,
    Microphone,
    RecordedAudio,
    LiveTranscription,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpeechRequirements {
    pub playback: bool,
    pub waveform: bool,
    pub recording: bool,
    pub assessment: bool,
}

impl SpeechRequirements {
    pub const fn required(self) -> bool {
        self.playback || self.waveform || self.recording || self.assessment
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpeechAvailability {
    pub browser: bool,
    pub local: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoSpeechProvider(pub SpeechOperation);

impl SpeechOperation {
    pub const fn browser_supported(self) -> bool {
        matches!(self, Self::Playback | Self::Microphone)
    }

    pub fn select(
        self,
        preferred: SpeechProvider,
        availability: SpeechAvailability,
    ) -> Result<SpeechProvider, NoSpeechProvider> {
        let browser = availability.browser && self.browser_supported();
        match preferred {
            SpeechProvider::Browser if browser => Ok(SpeechProvider::Browser),
            SpeechProvider::Local if availability.local => Ok(SpeechProvider::Local),
            _ if browser => Ok(SpeechProvider::Browser),
            _ if availability.local => Ok(SpeechProvider::Local),
            _ => Err(NoSpeechProvider(self)),
        }
    }
}

impl TtsProvider {
    pub const fn fallback_order(self) -> [Self; 3] {
        match self {
            Self::Browser => [Self::Browser, Self::Recorded, Self::Local],
            Self::Automatic | Self::Local => [Self::Local, Self::Recorded, Self::Browser],
            Self::Recorded => [Self::Recorded, Self::Local, Self::Browser],
        }
    }
}

impl From<SttProvider> for SpeechProvider {
    fn from(value: SttProvider) -> Self {
        match value {
            SttProvider::Browser => Self::Browser,
            SttProvider::Local => Self::Local,
        }
    }
}

impl Display for NoSpeechProvider {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        let operation = match self.0 {
            SpeechOperation::Playback => "pronunciation playback",
            SpeechOperation::Waveform => "audio waveform generation",
            SpeechOperation::Microphone => "microphone recognition",
            SpeechOperation::RecordedAudio => "recorded-audio transcription",
            SpeechOperation::LiveTranscription => "live transcription",
        };
        write!(formatter, "No speech provider is available for {operation}")
    }
}

impl Error for NoSpeechProvider {}
