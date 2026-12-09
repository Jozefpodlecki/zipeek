use serde::{Deserialize, Serialize};
use zipeek_pedagogy::learning::LearningTime;

use crate::statistics::LearningClock;

use super::{PracticeSession, PracticeSessionError};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum SessionEvidenceState {
    #[default]
    Pending,
    Incremental { acknowledged_through: usize },
    Fixed { completed_at: LearningTime, attempts: Vec<LearningTime> },
}

impl SessionEvidenceState {
    pub fn is_pending(&self) -> bool {
        matches!(self, Self::Pending)
    }

    pub fn valid_for(&self, session: &PracticeSession) -> bool {
        match self {
            Self::Pending => true,
            Self::Incremental { acknowledged_through } => {
                session.submits_incrementally() && *acknowledged_through <= session.current
            }
            Self::Fixed { completed_at, attempts } => {
                !session.submits_incrementally()
                    && session.is_completed()
                    && session.completed_at.is_some_and(|at| at.timestamp_millis() == completed_at.utc_ms)
                    && completed_at.validate().is_ok()
                    && attempts.len() == session.steps.len()
                    && attempts.iter().zip(&session.steps).all(|(time, step)| {
                        time.validate().is_ok()
                            && step.finished_at.is_some_and(|at| at.timestamp_millis() == time.utc_ms)
                    })
            }
        }
    }
}

impl PracticeSession {
    pub(super) fn acknowledged_through(&self) -> usize {
        match &self.evidence {
            SessionEvidenceState::Incremental { acknowledged_through } => *acknowledged_through,
            _ => 0,
        }
    }

    pub(super) fn acknowledge_through(&mut self, through: usize) -> Result<(), PracticeSessionError> {
        if !self.submits_incrementally() || through < self.acknowledged_through() || through > self.current {
            return Err(PracticeSessionError::InvalidStoredSession);
        }
        self.evidence = SessionEvidenceState::Incremental { acknowledged_through: through };
        Ok(())
    }

    pub fn fixed_evidence_times(&self) -> Option<(&LearningTime, &[LearningTime])> {
        match &self.evidence {
            SessionEvidenceState::Fixed { completed_at, attempts } => Some((completed_at, attempts)),
            _ => None,
        }
    }

    pub(super) fn capture_fixed_evidence(&mut self) -> Result<(), PracticeSessionError> {
        if self.submits_incrementally() || !self.is_completed() {
            return Err(PracticeSessionError::NotReady);
        }
        if self.fixed_evidence_times().is_some() {
            return Ok(());
        }
        let capture = |timestamp| LearningClock::capture(timestamp)
            .map_err(|error| PracticeSessionError::Storage(error.to_string()));
        let completed_at = capture(self.completed_at.ok_or(PracticeSessionError::InvalidResult)?.timestamp_millis())?;
        let attempts = self.steps.iter().map(|step| {
            capture(step.finished_at.ok_or(PracticeSessionError::InvalidResult)?.timestamp_millis())
        }).collect::<Result<Vec<_>, _>>()?;
        self.evidence = SessionEvidenceState::Fixed { completed_at, attempts };
        Ok(())
    }

    pub fn same_progress_as(&self, other: &Self) -> bool {
        let Self {
            id, revision, current, vocabulary, sentences, exercise_configurations,
            created_at, started_at, session_mode, scheduling_seed, matching_mistake_tolerance,
            recognition_policy, evidence_submission, completed_at, steps, evidence: _,
        } = self;
        id == &other.id
            && revision == &other.revision
            && current == &other.current
            && vocabulary == &other.vocabulary
            && sentences == &other.sentences
            && exercise_configurations == &other.exercise_configurations
            && created_at == &other.created_at
            && started_at == &other.started_at
            && session_mode == &other.session_mode
            && scheduling_seed == &other.scheduling_seed
            && matching_mistake_tolerance == &other.matching_mistake_tolerance
            && recognition_policy == &other.recognition_policy
            && evidence_submission == &other.evidence_submission
            && completed_at == &other.completed_at
            && steps == &other.steps
    }
}
