//! Descriptive recorded-audio and reference preparation, independent of STT
//! recognition and learning evidence.
use wasm_bindgen::JsValue;
use zipeek_application::speech::PronunciationRequest;
use zipeek_browser::local_speech::{self, AcousticMeasurements};

use super::{PreparedPronunciation, SpeechError, SpeechMode, SpeechService};

#[derive(Clone, PartialEq)]
pub struct AcousticComparison {
    pub learner: AcousticMeasurements,
    pub reference: Option<ReferenceMeasurement>,
}

#[derive(Clone, PartialEq)]
pub enum ReferenceMeasurement {
    Ready {
        pronunciation: PreparedPronunciation,
        measurement: AcousticMeasurements,
    },
    Unavailable(String),
}

impl SpeechService {
    /// Keep the learner measurements even if the optional reference cannot be
    /// prepared. The caller owns the cancellable future and recording identity.
    pub async fn compare_recording_pitch(
        &self,
        url: &str,
        target: Option<&PronunciationRequest>,
        reference: Option<PreparedPronunciation>,
    ) -> Result<AcousticComparison, SpeechError> {
        if self.mode == SpeechMode::Silent {
            return Err(SpeechError::Local(JsValue::from_str("Acoustic analysis is unavailable in silent speech mode.")));
        }
        let capabilities = local_speech::service_capabilities().await.map_err(SpeechError::Local)?;
        if !capabilities.acoustic_analysis {
            return Err(SpeechError::Local(JsValue::from_str("Local speech does not support acoustic analysis.")));
        }
        let learner = local_speech::analyze_recording(url).await.map_err(SpeechError::Local)?;
        let reference = match target {
            Some(target) if target.language() == "zh-CN" => {
                Some(self.measure_reference(target, reference).await)
            }
            _ => None,
        };
        Ok(AcousticComparison { learner, reference })
    }

    async fn measure_reference(
        &self,
        target: &PronunciationRequest,
        prepared: Option<PreparedPronunciation>,
    ) -> ReferenceMeasurement {
        let pronunciation = match prepared.filter(|value| value.matches_target(target) && value.is_continuous_reference()) {
            Some(prepared) => prepared,
            None => match self.prepare_continuous_reference(target).await {
                Ok(prepared) => prepared,
                Err(error) => return ReferenceMeasurement::Unavailable(error.to_string()),
            },
        };
        match pronunciation.acoustic_measurements().await {
            Ok(Some(measurement)) => ReferenceMeasurement::Ready { pronunciation, measurement },
            Ok(None) => ReferenceMeasurement::Unavailable(
                "The configured source does not provide one continuous reference recording.".into(),
            ),
            Err(error) => ReferenceMeasurement::Unavailable(error.to_string()),
        }
    }
}
