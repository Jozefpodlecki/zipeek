use std::{error::Error, fmt, rc::Rc};
use wasm_bindgen::JsValue;
use zipeek_application::speech::NoSpeechProvider;
use zipeek_browser::speech::RecognitionError;

use crate::preferences::PreferencesError;

#[derive(Clone, Debug)]
pub enum SpeechError {
    InvalidText,
    Cancelled,
    PlaybackFailed,
    RecordedPlayback(String),
    AudioPlayback(JsValue),
    MicrophoneUnavailable(JsValue),
    NoProvider(NoSpeechProvider),
    Preferences(Rc<PreferencesError>),
    Local(JsValue),
    Recognition(RecognitionError),
    BrowserUnavailable,
    Browser(JsValue),
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoProvider(error) => error.fmt(formatter),
            Self::Preferences(error) => {
                write!(formatter, "Speech preferences unavailable: {error}")
            }
            Self::Recognition(error) => error.fmt(formatter),
            Self::Local(error) => match error.as_string() {
                Some(message) => write!(formatter, "Local speech failed: {message}"),
                None => write!(formatter, "Local speech failed: {error:?}"),
            },
            Self::Cancelled => formatter.write_str("Speech operation cancelled"),
            Self::PlaybackFailed => formatter.write_str("Browser speech playback failed"),
            Self::AudioPlayback(error) => write!(formatter, "Audio playback failed: {error:?}"),
            Self::MicrophoneUnavailable(error) => match error.as_string() {
                Some(message) => write!(formatter, "Microphone recording unavailable: {message}"),
                None => write!(formatter, "Microphone recording unavailable: {error:?}"),
            },
            Self::RecordedPlayback(error) => {
                write!(formatter, "Recorded speech playback failed: {error}")
            }
            Self::InvalidText => formatter.write_str("No valid Mandarin text to pronounce"),
            Self::BrowserUnavailable => {
                formatter.write_str("Browser speech synthesis is unavailable")
            }
            Self::Browser(error) => write!(formatter, "Browser speech synthesis failed: {error:?}"),
        }
    }
}

impl From<JsValue> for SpeechError {
    fn from(error: JsValue) -> Self {
        Self::Browser(error)
    }
}

impl PartialEq for SpeechError {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::InvalidText, Self::InvalidText)
            | (Self::Cancelled, Self::Cancelled)
            | (Self::PlaybackFailed, Self::PlaybackFailed)
            | (Self::BrowserUnavailable, Self::BrowserUnavailable) => true,
            (Self::RecordedPlayback(left), Self::RecordedPlayback(right)) => left == right,
            (Self::MicrophoneUnavailable(left), Self::MicrophoneUnavailable(right)) => {
                left == right
            }
            (Self::AudioPlayback(left), Self::AudioPlayback(right))
            | (Self::Local(left), Self::Local(right))
            | (Self::Browser(left), Self::Browser(right)) => left == right,
            (Self::NoProvider(left), Self::NoProvider(right)) => left == right,
            (Self::Preferences(left), Self::Preferences(right)) => Rc::ptr_eq(left, right),
            (Self::Recognition(left), Self::Recognition(right)) => left == right,
            _ => false,
        }
    }
}

impl From<PreferencesError> for SpeechError {
    fn from(error: PreferencesError) -> Self {
        Self::Preferences(Rc::new(error))
    }
}

impl Error for SpeechError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NoProvider(error) => Some(error),
            Self::Preferences(error) => Some(error.as_ref()),
            Self::Recognition(error) => Some(error),
            _ => None,
        }
    }
}
