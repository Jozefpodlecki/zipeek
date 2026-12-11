use super::{MAX_REALTIME_FRAME_BYTES, RealtimeGenerationRequest, RealtimeProtocolError};
use crate::failure::AiFailure;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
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
pub enum ServerFrame {
    Started {
        request_id: String,
    },
    Delta {
        request_id: String,
        text: String,
    },
    ReasoningDelta {
        request_id: String,
        text: String,
    },
    Completed {
        request_id: String,
    },
    Cancelled {
        request_id: String,
    },
    Failed {
        request_id: String,
        failure: AiFailure,
    },
    Pong {
        request_id: String,
    },
}

impl ClientFrame {
    pub fn parse(raw: &[u8]) -> Result<Self, RealtimeProtocolError> {
        if raw.len() > MAX_REALTIME_FRAME_BYTES {
            return Err(RealtimeProtocolError::FrameTooLarge);
        }
        let frame: Self = postcard::from_bytes(raw).map_err(RealtimeProtocolError::Decode)?;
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
            return Err(RealtimeProtocolError::InvalidRequestId);
        }
        if let Self::Start { request, .. } = &frame {
            request.validate()?;
        }
        Ok(frame)
    }

    pub fn encode(&self) -> Result<Vec<u8>, RealtimeProtocolError> {
        let bytes = postcard::to_allocvec(self).map_err(RealtimeProtocolError::Encode)?;
        Self::parse(&bytes)?;
        Ok(bytes)
    }
}
