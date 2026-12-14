use zipeek_ai_protocol::failure::{AiFailure, AiFailureClass};
use zipeek_ai_protocol::sentence_assessment::{self, SentenceAssessment};
use zipeek_core::material::SentenceDraft;

use super::AiRuntime;

impl AiRuntime {
    pub async fn assess_sentence(
        &self,
        draft: &SentenceDraft,
    ) -> Result<SentenceAssessment, AiFailure> {
        let configured = self.configuration();
        let raw = self
            .complete_exercise_json(
                &configured.url,
                &configured.model,
                sentence_assessment::messages(draft),
                "sentence_assessment",
                sentence_assessment::json_schema(),
                4096,
            )
            .await?;
        sentence_assessment::parse(&raw, draft)
            .map_err(|error| AiFailure::new(AiFailureClass::InvalidResponse, format!("Invalid sentence assessment: {error:?}")))
    }
}
