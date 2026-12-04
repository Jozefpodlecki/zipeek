use std::{error::Error, fmt};

#[derive(Debug)]
pub enum RealtimeProtocolError {
    FrameTooLarge,
    Decode(postcard::Error),
    Encode(postcard::Error),
    InvalidRequestId,
    InvalidMessageCount,
    InvalidMessage,
    InvalidTokenBudget,
    InvalidTemperature,
}

impl fmt::Display for RealtimeProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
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
