use zipeek_pedagogy::RecognitionPolicy;

use super::{PracticeSession, SessionStateError};
use crate::preferences::EvidenceSubmission;

pub struct LearningPreferences {
    recognition_policy: RecognitionPolicy,
    evidence_submission: EvidenceSubmission,
}

impl LearningPreferences {
    pub fn new(
        recognition_policy: RecognitionPolicy,
        evidence_submission: EvidenceSubmission,
    ) -> Result<Self, String> {
        if !recognition_policy.valid() {
            return Err("Invalid recognition policy".into());
        }
        Ok(Self {
            recognition_policy,
            evidence_submission,
        })
    }

    pub fn prepare(
        self,
        mut session: PracticeSession,
    ) -> Result<PracticeSession, SessionStateError> {
        session.recognition_policy = self.recognition_policy;
        session.evidence_submission = if session.session_mode.is_endless() {
            EvidenceSubmission::Incremental
        } else {
            self.evidence_submission
        };
        session.validate()?;
        Ok(session)
    }
}
