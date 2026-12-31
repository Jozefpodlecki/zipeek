mod client;
mod directory;
mod error;
mod model;

pub use client::SpeechReply;
pub use error::SpeechError;

#[derive(Default)]
pub struct NativeSpeech;

impl NativeSpeech {
    #[cfg(feature = "paired-speech")]
    pub async fn request_paired(
        &self,
        profile: &crate::pairing::PairingBundle,
        operation: String,
        bytes: Vec<u8>,
    ) -> Result<SpeechReply, SpeechError> {
        client::request_paired(profile, operation, bytes).await
    }
    pub fn new() -> Self {
        Self
    }

    pub async fn reveal_cache_directory(&self) -> Result<(), SpeechError> {
        let reply = self
            .request("tts-cache-directory".to_owned(), Vec::new())
            .await?;
        let path = String::from_utf8(reply.bytes)
            .map_err(|error| SpeechError::Directory(error.to_string()))?;
        tokio::task::spawn_blocking(move || directory::open(&path))
            .await
            .map_err(|_| SpeechError::TaskFailed)?
    }

    pub async fn request(
        &self,
        operation: String,
        bytes: Vec<u8>,
    ) -> Result<SpeechReply, SpeechError> {
        client::request(operation, bytes).await
    }
}
