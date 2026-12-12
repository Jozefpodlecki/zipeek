use zipeek_pedagogy::learning::LearningTime;

use super::{PracticeSession, SessionStateError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingPreference {
    Enabled,
    Disabled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompletionDisposition {
    Recorded,
    NotRecorded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum EvidenceMatch {
    Missing,
    Identical,
    Conflicting,
}

pub(super) fn compare_evidence(recorded: Option<&str>, expected: &str) -> EvidenceMatch {
    match recorded {
        None => EvidenceMatch::Missing,
        Some(value) if value == expected => EvidenceMatch::Identical,
        Some(_) => EvidenceMatch::Conflicting,
    }
}

pub(super) fn compare_fixed_evidence(recorded: &[String], expected: &str) -> EvidenceMatch {
    match recorded {
        [] => EvidenceMatch::Missing,
        [value] => compare_evidence(Some(value), expected),
        _ => EvidenceMatch::Conflicting,
    }
}

impl PracticeSession {
    pub(super) fn incremental_disposition(
        &self,
    ) -> Result<CompletionDisposition, SessionStateError> {
        if !self.submits_incrementally() {
            return Ok(CompletionDisposition::NotRecorded);
        }
        self.validate()?;
        Ok(
            if self.steps[..self.current]
                .iter()
                .any(|step| step.learning_time.is_some())
            {
                CompletionDisposition::Recorded
            } else {
                CompletionDisposition::NotRecorded
            },
        )
    }

    pub fn capture_incremental_rounds<E>(
        &mut self,
        previous_current: usize,
        mut capture: impl FnMut(i64) -> Result<LearningTime, E>,
    ) -> Result<(), E>
    where
        E: From<SessionStateError>,
    {
        let steps = self
            .steps
            .get_mut(previous_current..self.current)
            .ok_or(SessionStateError::InvalidStoredSession)?;
        for step in steps {
            let timestamp = step.finished_at.ok_or(SessionStateError::InvalidResult)?;
            step.learning_time = Some(capture(timestamp.timestamp_millis())?);
        }
        Ok(())
    }

    pub fn resume_current(&mut self) -> Result<bool, SessionStateError> {
        if self.is_completed() || !self.start_current()? {
            return Ok(false);
        }
        self.revision = self
            .revision
            .checked_add(1)
            .ok_or(SessionStateError::OutOfDate)?;
        Ok(true)
    }
}
