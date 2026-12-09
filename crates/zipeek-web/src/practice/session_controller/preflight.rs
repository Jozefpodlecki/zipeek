use crate::platform::ai::AiRuntime;
use crate::speech::SpeechService;
use zipeek_core::practice::ExerciseVariant;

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

    pub async fn check(&self, text_ai: bool, waveform: bool) -> Result<(), SessionLaunchError> {
        if text_ai && self.ai.configuration().model.trim().is_empty() {
            return Err(SessionLaunchError::MissingAiModel);
        }
        if waveform {
            self.speech.require_waveform().await.map_err(SessionLaunchError::SpeechPreflight)?;
        }
        Ok(())
    }
}

pub fn needs_waveform(variants: impl IntoIterator<Item = ExerciseVariant>) -> bool {
    variants.into_iter().any(|variant| matches!(variant, ExerciseVariant::MatchingAudioHanzi | ExerciseVariant::MatchingAudioMeaning))
}
