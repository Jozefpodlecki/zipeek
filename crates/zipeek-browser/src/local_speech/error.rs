use js_sys::Reflect;

use std::fmt;
use wasm_bindgen::JsValue;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechError {
    PermissionDenied,
    DeviceUnavailable,
    BrowserUnavailable,
    RecordingFailed,
    PlaybackFailed,
    DecodeFailed,
    TransportFailed,
    InvalidAudio,
    Cancelled,
    JavaScript(String),
}

impl SpeechError {
    pub fn from_browser_error(error: &JsValue) -> Self {
        let name = Reflect::get(error, &JsValue::from_str("name"))
            .ok()
            .and_then(|value| value.as_string());
        match name.as_deref() {
            Some("NotAllowedError" | "PermissionDeniedError" | "SecurityError") => {
                Self::PermissionDenied
            }
            Some("NotFoundError" | "DevicesNotFoundError" | "NotReadableError") => {
                Self::DeviceUnavailable
            }
            Some("AbortError") => Self::Cancelled,
            Some("NotSupportedError") => Self::BrowserUnavailable,
            _ => Self::JavaScript(
                error
                    .as_string()
                    .unwrap_or_else(|| "Browser operation failed".to_owned()),
            ),
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::PermissionDenied => "Microphone permission denied",
            Self::DeviceUnavailable => "Microphone device unavailable",
            Self::BrowserUnavailable => {
                "This browser does not support the requested speech operation"
            }
            Self::RecordingFailed => "Microphone recording failed",
            Self::PlaybackFailed => "Browser could not play the audio",
            Self::DecodeFailed => "Unable to decode the recorded audio",
            Self::TransportFailed => "Local speech service request failed",
            Self::InvalidAudio => "Invalid speech audio",
            Self::Cancelled => "Speech operation cancelled",
            Self::JavaScript(message) => message,
        }
    }
}

impl fmt::Display for SpeechError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.message())
    }
}

impl From<SpeechError> for JsValue {
    fn from(error: SpeechError) -> Self {
        JsValue::from_str(error.message())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typed_errors_have_stable_user_messages() {
        assert_eq!(
            SpeechError::PermissionDenied.message(),
            "Microphone permission denied"
        );
        assert_eq!(
            SpeechError::Cancelled.message(),
            "Speech operation cancelled"
        );
        assert_eq!(
            SpeechError::InvalidAudio.to_string(),
            "Invalid speech audio"
        );
    }
}
