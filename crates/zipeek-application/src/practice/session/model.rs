use super::{PracticeSessionId, SentenceSnapshot, SessionVocabulary};
use super::evidence::SessionEvidenceState;
use crate::practice::GenerationFailure;
use crate::preferences::EvidenceSubmission;
use crate::practice::{ExerciseConfiguration, SessionMode};
use zipeek_pedagogy::RecognitionPolicy;
use zipeek_pedagogy::learning::LearningTime;

use zipeek_pedagogy::learning::assessment::ExerciseOutcome;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExerciseReadiness {
    Ready,
    Unavailable(String),
    NeedsGeneration,
    Queued,
    Generating,
    Failed(GenerationFailure),
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeStep {
    pub id: String,
    pub exercise_id: String,
    pub configuration_id: String,
    pub instance_seed: u64,
    pub readiness: ExerciseReadiness,
    pub outcome: Option<ExerciseOutcome>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub learning_time: Option<LearningTime>,
    pub generated_instance: Option<String>,
    pub generation_attempt: u32,
    #[serde(default)]
    pub quiz_format: Option<String>,
    #[serde(default)]
    pub reverse_matching: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PracticeSession {
    pub id: PracticeSessionId,
    pub revision: u64,
    pub current: usize,
    pub vocabulary: SessionVocabulary,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sentences: Option<SentenceSnapshot>,
    pub exercise_configurations: BTreeMap<String, ExerciseConfiguration>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub session_mode: SessionMode,
    #[serde(default)]
    pub scheduling_seed: u64,
    #[serde(default)]
    pub matching_mistake_tolerance: u8,
    pub recognition_policy: RecognitionPolicy,
    pub evidence_submission: EvidenceSubmission,
    #[serde(default, skip_serializing_if = "SessionEvidenceState::is_pending")]
    pub(super) evidence: SessionEvidenceState,

    pub completed_at: Option<DateTime<Utc>>,
    pub steps: Vec<PracticeStep>,
}

