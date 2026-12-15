use super::{PreparedPronunciation, PronunciationPayload, SpeechError, SpeechMode, SpeechService};
use std::rc::Rc;
use thiserror::Error;
use zipeek_application::speech::{
    PronunciationRequest, PronunciationRequirement, PronunciationSource,
};
use zipeek_browser::files::{AudioDownloadError, download_audio_blob};

#[derive(Debug, Error)]
pub enum PronunciationDownloadError {
    #[error(transparent)]
    Preparation(#[from] SpeechError),
    #[error("Browser speech synthesis does not expose an audio file")]
    BrowserSynthesis,
    #[error("This pronunciation consists of separate recordings, not one audio file")]
    SeparateRecordings,
    #[error("No audio file is available for this pronunciation")]
    Unavailable,
    #[error("A pronunciation download is already in progress")]
    Busy,
    #[error("The application document is unavailable")]
    DocumentUnavailable,
    #[error(transparent)]
    Download(#[from] AudioDownloadError),
}

impl PreparedPronunciation {
    pub fn can_download(&self) -> bool {
        matches!(&self.payload, PronunciationPayload::Audio(audio) if audio.clips.iter().count() == 1)
    }

    async fn download(&self, service: &SpeechService) -> Result<(), PronunciationDownloadError> {
        let audio = match &self.payload {
            PronunciationPayload::Audio(audio) => audio,
            PronunciationPayload::Native => return Err(PronunciationDownloadError::BrowserSynthesis),
            PronunciationPayload::Silent => return Err(PronunciationDownloadError::Unavailable),
        };
        let mut clips = audio.clips.iter();
        let clip = clips.next().ok_or(PronunciationDownloadError::Unavailable)?;
        if clips.next().is_some() {
            return Err(PronunciationDownloadError::SeparateRecordings);
        }
        let document = service
            .window
            .document()
            .ok_or(PronunciationDownloadError::DocumentUnavailable)?;
        let text = self.request.text();
        let stem = match self.request.reading() {
            Some(reading) => format!("pronunciation-{text}-{reading}"),
            None => format!("pronunciation-{text}"),
        };
        download_audio_blob(&document, clip, &stem).await?;
        Ok(())
    }
}

impl SpeechService {
    /// A synchronous availability hint. Resolution may still discover that a recorded
    /// pronunciation is made of multiple clips or that synthesis is unavailable.
    pub fn can_download_mandarin(&self, text: &str, reading: Option<&str>) -> bool {
        if self.mode == SpeechMode::Silent {
            return false;
        }
        PronunciationRequest::new(text, "zh-CN", reading)
            .and_then(|request| self.pronunciation_plan(&request).ok())
            .and_then(|plan| plan.first())
            .is_some_and(|source| source != PronunciationSource::Browser)
    }

    pub async fn download_mandarin(
        &self,
        text: &str,
        reading: Option<&str>,
    ) -> Result<(), PronunciationDownloadError> {
        let _ticket = self
            .state
            .download_requests
            .try_begin()
            .ok_or(PronunciationDownloadError::Busy)?;
        if self.mode == SpeechMode::Silent {
            return Err(PronunciationDownloadError::Unavailable);
        }
        let request = Rc::new(
            PronunciationRequest::new(text, "zh-CN", reading).ok_or(SpeechError::InvalidText)?,
        );
        let plan = self.pronunciation_plan(&request)?;
        let resolved = self
            .resolve_pronunciation(request, plan, PronunciationRequirement::Playback)
            .await?;
        // Use the selected playback source, not an alternate voice chosen just for export.
        resolved.prepared.download(self).await
    }

    pub async fn download_prepared(
        &self,
        pronunciation: &PreparedPronunciation,
    ) -> Result<(), PronunciationDownloadError> {
        let _ticket = self
            .state
            .download_requests
            .try_begin()
            .ok_or(PronunciationDownloadError::Busy)?;
        pronunciation.download(self).await
    }
}
