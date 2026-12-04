mod error;
mod frame;
mod request;

pub use error::RealtimeProtocolError;
pub use frame::{ClientFrame, ServerFrame};
pub use request::{
    RealtimeFormat, RealtimeGenerationRequest, RealtimeMessage, RealtimeReasoningMode, RealtimeRole,
};

pub const MAX_REALTIME_FRAME_BYTES: usize = 16 * 1024;

#[cfg(test)]
mod tests;
