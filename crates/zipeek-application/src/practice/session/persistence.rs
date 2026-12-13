use super::{PracticeSession, SessionStateError};

impl PracticeSession {
    pub fn merge_successor(&self, successor: &Self) -> Result<Self, SessionStateError> {
        successor.validate()?;
        if self.revision.checked_add(1) != Some(successor.revision)
            || self.material != successor.material
            || self.vocabulary != successor.vocabulary
            || self.exercise_configurations != successor.exercise_configurations
            || self.created_at != successor.created_at
            || self.scheduling_seed != successor.scheduling_seed
            || self.matching_mistake_tolerance != successor.matching_mistake_tolerance
            || (self.started_at.is_some() && self.started_at != successor.started_at)
            || (self.completed_at.is_some() && self.completed_at != successor.completed_at)
            || self.sentences != successor.sentences
            || self.builder_sentences != successor.builder_sentences
            || self.recognition_policy != successor.recognition_policy
            || self.evidence_submission != successor.evidence_submission
            || self.session_mode != successor.session_mode
            || successor.current < self.current
            || successor.steps.get(..self.current) != self.steps.get(..self.current)
        {
            return Err(SessionStateError::OutOfDate);
        }
        let mut saved = successor.clone();
        saved.evidence = self.evidence.clone();
        saved.validate()?;
        Ok(saved)
    }
}
