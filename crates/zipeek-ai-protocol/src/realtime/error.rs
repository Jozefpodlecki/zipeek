use fmt::Display;
use fmt::Formatter;
use fmt::Result as FmtResult;
use postcard::Error as PostcardError;
use std::{error::Error, fmt};

#[derive(Debug)]
pub enum RealtimeProtocolError {
    FrameTooLarge,
    Decode(PostcardError),
    Encode(PostcardError),
    InvalidRequestId,
    InvalidMessageCount,
    InvalidMessage,
    InvalidTokenBudget,
    InvalidTemperature,
}

impl Display for RealtimeProtocolError {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let description = match self {
            Self::FrameTooLarge => "Realtime request frame exceeds size limit",
            Self::Decode(_) => "Invalid realtime request frame",
            Self::Encode(_) => "Could not encode realtime request",
            Self::InvalidRequestId => "Invalid realtime request identifier",
            Self::InvalidMessageCount => {
                "Realtime conversation must contain between 1 and 32 messages"
            }
            Self::InvalidMessage => "Invalid realtime conversation message",
            Self::InvalidTokenBudget => "Invalid realtime output token budget",
            Self::InvalidTemperature => "Invalid realtime temperature",
        };
        f.write_str(description)
    }
}

impl Error for RealtimeProtocolError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Decode(error) | Self::Encode(error) => Some(error),
            _ => None,
        }
    }
}
