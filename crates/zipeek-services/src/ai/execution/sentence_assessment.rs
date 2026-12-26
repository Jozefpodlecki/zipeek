use super::AiRuntime;
use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};
use zipeek_ai_protocol::sentence_assessment::{self, AssessmentRegistration, SentenceAssessment};
use zipeek_core::{ModelProvenance, material::*};

impl AiRuntime {
    pub async fn assess_sentence(
        &self,
        draft: &SentenceDraft,
        registry: &DictionaryWritingProfile,
        revision: Revision,
        registration: &AssessmentRegistration,
    ) -> Result<SentenceAssessment, AiFailure> {
        let configured = self.configuration();
        let provenance = ModelProvenance {
            provider: configured.url.clone(),
            model: configured.model.clone(),
        };
        let request = registration
            .prepare(draft, registry, revision, Some(provenance))
            .map_err(|error| {
                AiFailure::new(
                    AiFailureClass::RequestRejected,
                    format!("Unsupported assessment: {error:?}"),
                )
            })?;
        let messages = sentence_assessment::messages(&request).map_err(|error| {
            AiFailure::new(
                AiFailureClass::RequestRejected,
                format!("Invalid assessment request: {error:?}"),
            )
        })?;
        let raw = self
            .complete_exercise_json(
                &configured.url,
                &configured.model,
                messages,
                "sentence_assessment",
                sentence_assessment::schema_for(&request),
                8192,
            )
            .await?;
        sentence_assessment::parse(&raw, &request).map_err(|error| {
            AiFailure::new(
                AiFailureClass::InvalidResponse,
                format!("Invalid sentence assessment: {error:?}"),
            )
        })
    }
}
