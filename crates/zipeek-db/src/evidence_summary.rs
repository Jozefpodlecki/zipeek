use std::collections::BTreeSet;
use zipeek_pedagogy::learning::assessment::{ExerciseOutcome, ExerciseVerdict};
use zipeek_pedagogy::learning::{LearningEvent, LearningEventKind};

#[derive(Debug, thiserror::Error)]
pub enum EvidenceError {
    #[error("Cannot decode learning evidence: {0}")]
    Decode(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PracticeOutcomeSummary {
    pub sessions: u64,
    pub scored_steps: u64,
    pub completed_steps: u64,
    pub skipped_steps: u64,
    pub earned_points: u64,
    pub possible_points: u64,
    pub utc_completion_dates: u64,
}

impl PracticeOutcomeSummary {
    pub fn from_evidence_rows<'a>(
        rows: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, EvidenceError> {
        let mut result = Self::default();
        let mut dates = BTreeSet::new();
        let mut ids = BTreeSet::new();
        let mut sessions = BTreeSet::new();
        for (id, json) in rows {
            let event = LearningEvent::decode(json)
                .map_err(|error| EvidenceError::Decode(error.to_string()))?;
            if event.id.0 != id || !ids.insert(id) {
                return Err(EvidenceError::Decode(
                    "Invalid or duplicate event identity".into(),
                ));
            }
            let session_id = event.logical_session_id().0.clone();
            let LearningEventKind::Practice { attempts } = event.activity else {
                continue;
            };
            sessions.insert(session_id);
            dates.insert(event.completed_at.utc_ms.div_euclid(86_400_000));
            for attempt in attempts {
                match attempt.outcome {
                    ExerciseOutcome::Assessed(value) => {
                        result.scored_steps += 1;
                        result.possible_points += 1;
                        result.earned_points +=
                            u64::from(value.verdict == ExerciseVerdict::Correct);
                    }
                    ExerciseOutcome::Scored { earned, possible } => {
                        result.scored_steps += 1;
                        result.earned_points += u64::from(earned);
                        result.possible_points += u64::from(possible);
                    }
                    ExerciseOutcome::Completed => result.completed_steps += 1,
                    ExerciseOutcome::Skipped => result.skipped_steps += 1,
                }
            }
        }
        result.sessions = sessions.len() as u64;
        result.utc_completion_dates = dates.len() as u64;
        Ok(result)
    }

    pub(crate) fn from_transport_counts(
        sessions: u64,
        scored_steps: u64,
        completed_steps: u64,
        skipped_steps: u64,
        earned_points: u64,
        possible_points: u64,
        utc_completion_dates: u64,
    ) -> Self {
        Self {
            sessions,
            scored_steps,
            completed_steps,
            skipped_steps,
            earned_points,
            possible_points,
            utc_completion_dates,
        }
    }
}
