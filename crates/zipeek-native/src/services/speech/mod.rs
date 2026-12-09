mod client;
mod error;
mod model;

pub use client::SpeechReply;
pub use error::SpeechError;

#[derive(Default)]
pub struct NativeSpeech;

impl NativeSpeech {
    pub fn new() -> Self {
        Self
    }

    pub async fn request(
        &self,
        operation: String,
        bytes: Vec<u8>,
    ) -> Result<SpeechReply, SpeechError> {
        client::request(operation, bytes).await
    }
}
