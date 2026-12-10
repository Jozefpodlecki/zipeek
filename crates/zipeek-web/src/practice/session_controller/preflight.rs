use crate::platform::ai::AiRuntime;
use crate::speech::SpeechService;
use zipeek_application::practice::session::SessionRequirements;

use super::SessionLaunchError;

#[derive(Clone)]
pub(super) struct CapabilityPreflight {
    ai: AiRuntime,
    speech: SpeechService,
}

impl CapabilityPreflight {
    pub fn new(ai: AiRuntime, speech: SpeechService) -> Self {
        Self { ai, speech }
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
        Ok(())
    }
}
