use zipeek_services::image::ImageService;
use zipeek_services::image_generation::check_health;
use crate::platform::ai::AiRuntime;
use crate::speech::SpeechService;
use zipeek_application::practice::session::SessionRequirements;

use super::SessionLaunchError;

#[derive(Clone)]
pub(super) struct CapabilityPreflight {
    ai: AiRuntime,
    speech: SpeechService,
    image: ImageService,
    image_endpoint: String,
}

impl CapabilityPreflight {
    pub fn new(
        ai: AiRuntime,
        speech: SpeechService,
        image: ImageService,
        image_endpoint: String,
    ) -> Self {
        Self {
            ai,
            speech,
            image,
            image_endpoint,
        }
    }

    pub async fn check(&self, requirements: SessionRequirements) -> Result<(), SessionLaunchError> {
        if requirements.text_ai && self.ai.configuration().model.trim().is_empty() {
            return Err(SessionLaunchError::MissingAiModel);
        }
        if requirements.waveform {
            self.speech
                .require_waveform()
                .await
                .map_err(SessionLaunchError::SpeechPreflight)?;
        }
        if requirements.quiz_images {
            check_health(&self.image, &self.image_endpoint)
                .await
                .map_err(SessionLaunchError::ImagePreflight)?;
        }
        Ok(())
    }
}
