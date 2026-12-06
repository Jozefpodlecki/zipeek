use super::error::PracticeObservationError;
use crate::practice::session_store::valid_session_id;

use serde::{Deserialize, Serialize};
use zipeek_exercises::definition::supports_resumable_session_host;

use crate::practice::session_store::AssessmentCapability;
use crate::practice::session_store::ExerciseOutcome;
use crate::practice::session_store::PracticeStep;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeObservation {
    pub session_id: String,
    pub step_id: String,
    pub exercise_id: String,
    pub finished_at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activated_at_ms: Option<i64>,
    pub outcome: ExerciseOutcome,
}

impl PracticeObservation {
    pub fn from_step(
        session_id: &str,
        step: &PracticeStep,
    ) -> Result<Self, PracticeObservationError> {
        let outcome = step
            .outcome
            .clone()
            .ok_or(PracticeObservationError::MissingOutcome)?;
        let finished_at_ms = step
            .finished_at
            .as_ref()
            .ok_or(PracticeObservationError::MissingTimestamp)?
            .timestamp_millis();
        let activated_at_ms = step.started_at.as_ref().map(|time| time.timestamp_millis());
        let result = Self {
            session_id: session_id.to_owned(),
            step_id: step.id.clone(),
            exercise_id: step.exercise_id.clone(),
            finished_at_ms,
            activated_at_ms,
            outcome,
        };
        result.validate()?;
        Ok(result)
    }

    pub fn validate(&self) -> Result<(), PracticeObservationError> {
        if !valid_session_id(&self.session_id)
            || !self.step_id.starts_with(&format!("{}:", self.session_id))
            || !self.step_id[self.session_id.len() + 1..]
                .chars()
                .all(|c| c.is_ascii_digit())
            || self.step_id.len() == self.session_id.len() + 1
            || !supports_resumable_session_host(&self.exercise_id)
            || self.finished_at_ms <= 0
            || self
                .activated_at_ms
                .is_some_and(|start| start <= 0 || start > self.finished_at_ms)
        {
            return Err(PracticeObservationError::InvalidIdentityOrTimestamp);
        }
        match &self.outcome {
            ExerciseOutcome::Assessed(assessment) if !assessment.valid() => {
                Err(PracticeObservationError::InvalidAssessment)
            }
            _ => Ok(()),
        }
    }

    pub fn encoded(&self) -> Result<String, PracticeObservationError> {
        self.validate()?;
        serde_json::to_string(self).map_err(PracticeObservationError::Json)
    }

    pub fn decoded(raw: &str) -> Result<Self, PracticeObservationError> {
        let observation: Self =
            serde_json::from_str(raw).map_err(PracticeObservationError::Json)?;
        observation.validate()?;
        Ok(observation)
    }

    pub fn is_observational_only(&self) -> bool {
        match &self.outcome {
            ExerciseOutcome::Assessed(assessment) => {
                !assessment.item_evidence.is_empty()
                    && assessment.item_evidence.iter().all(|item| {
                        matches!(
                            item.capability,
                            AssessmentCapability::CharacterSequenceConstruction
                                | AssessmentCapability::LexicalCombination
                                | AssessmentCapability::HandwritingStrokeCompletion
                                | AssessmentCapability::PinyinReading
                                | AssessmentCapability::HanziTyping
                                | AssessmentCapability::EnglishGlossRecall
                                | AssessmentCapability::ChineseMeaningRecall
                                | AssessmentCapability::VocabularyMeaningMatching
                        )
                    })
            }
            _ => false,
        }
    }

    pub fn is_construction_only(&self) -> bool {
        use crate::practice::session_store::AssessmentCapability;
        match &self.outcome {
            ExerciseOutcome::Assessed(assessment) => {
                !assessment.item_evidence.is_empty()
                    && assessment.item_evidence.iter().all(|item| {
                        matches!(
                            item.capability,
                            AssessmentCapability::CharacterSequenceConstruction
                        )
                    })
            }
            _ => false,
        }
    }
}
