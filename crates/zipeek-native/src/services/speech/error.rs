use serde::{Serialize, Serializer};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SpeechError {
    #[error("Unsupported speech operation")]
    UnsupportedOperation,
    #[error("Speech request exceeds size limit")]
    PayloadTooLarge,
    #[error("Speech response exceeds size limit")]
    ResponseTooLarge,
    #[error("Speech service is unavailable: {0}")]
    Transport(String),
    #[error("Speech service responded with HTTP {0}")]
    Http(u16),
    #[error("Invalid speech audio response")]
    InvalidAudio,
    #[error("Could not open speech cache folder: {0}")]
    Directory(String),
    #[error("Speech worker task stopped")]
    TaskFailed,
}

impl Serialize for SpeechError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_error_remains_a_message() {
        let error = SpeechError::Http(503);
        assert_eq!(
            serde_json::to_value(error).unwrap(),
            "Speech service responded with HTTP 503"
        );
    }
}
