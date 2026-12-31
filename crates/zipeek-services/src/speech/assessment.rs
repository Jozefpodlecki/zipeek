use wasm_bindgen::JsValue;
use zipeek_browser::local_speech::{self, AssessmentResult};

use super::*;

#[derive(Clone, PartialEq)]
pub struct PronunciationAssessment {
    pub transcript: String,
    pub verification: TargetVerification,
    pub comparison: Option<AssessmentResult>,
    pub unavailable: Option<String>,
}

impl SpeechService {
    pub(super) async fn require_assessment(&self) -> Result<(), SpeechError> {
        let capabilities = local_speech::service_capabilities()
            .await
            .map_err(SpeechError::Local)?;
        if self.mode == SpeechMode::Silent
            || !capabilities.recognition
            || !capabilities.acoustic_analysis
            || capabilities
                .diagnostics
                .get("pronunciation_assessment")
                .map(String::as_str)
                != Some("true")
        {
            return Err(SpeechError::Local(JsValue::from_str(
                "Pronunciation comparison requires the current local speech service with speech recognition ready.",
            )));
        }
        Ok(())
    }

    pub async fn assess_pronunciation(
        &self,
        url: &str,
        target: &PronunciationRequest,
        reference: Option<PreparedPronunciation>,
    ) -> Result<PronunciationAssessment, SpeechError> {
        self.require_assessment().await?;
        let transcript = local_speech::transcribe_recording(url)
            .await
            .map_err(SpeechError::Local)?;
        let verification = target.verify_transcript(&transcript);
        let mut report = PronunciationAssessment {
            transcript,
            verification,
            comparison: None,
            unavailable: None,
        };
        if verification != TargetVerification::Match {
            report.unavailable = Some("The recognized words differ from the target. Record again before comparing syllables.".into());
            return Ok(report);
        }
        let Some(references) = reference
            .filter(|reference| reference.matches_target(target))
            .and_then(|reference| reference.assessment_references())
        else {
            report.unavailable = Some("No reading-specific recorded syllables are available for this target. You can continue without assessment.".into());
            return Ok(report);
        };
        match local_speech::assess_recording(url, &references).await {
            Ok(result) => report.comparison = Some(result),
            Err(error) => {
                report.unavailable = Some(error.as_string().unwrap_or_else(|| format!("{error:?}")))
            }
        }
        Ok(report)
    }
}
