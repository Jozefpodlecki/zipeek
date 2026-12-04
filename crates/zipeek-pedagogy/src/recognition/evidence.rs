use std::collections::HashMap;

use crate::local_day_number;

use super::model::{
    AssessmentFormat, DailyStatus, EvidenceError, MistakeAllowance, RecognitionEvent,
};

pub(super) const DAY_MS: i64 = 86_400_000;
const SESSION_LIMIT: usize = 4;
const DAILY_SUCCESSES: usize = 10;

#[derive(Default)]
pub(super) struct DayRecord {
    pub(super) correct: usize,
    pub(super) mistakes: usize,
    pub(super) per_session: HashMap<String, usize>,
    pub(super) status: Option<DailyStatus>,
    pub(super) qualified_at: Option<i64>,
}

impl DayRecord {
    pub(super) fn record<I>(
        &mut self,
        event: &RecognitionEvent<I>,
        allowance: MistakeAllowance,
        earliest_qualification: Option<i64>,
    ) {
        if self.status.is_some() {
            return;
        }
        if !event.correct {
            self.mistakes += 1;
            if self.mistakes > allowance.maximum() {
                self.status = Some(DailyStatus::Failed);
            }
        } else {
            let from_session = self
                .per_session
                .entry(event.session.session_id.clone())
                .or_default();
            if *from_session < SESSION_LIMIT {
                *from_session += 1;
                self.correct += 1;
            }
        }
        if event.correct
            && self.correct >= DAILY_SUCCESSES
            && self.per_session.len() >= 3
            && earliest_qualification.is_none_or(|at| event.occurred_at_utc_ms >= at)
        {
            self.status = Some(DailyStatus::Qualified);
            self.qualified_at = Some(event.occurred_at_utc_ms);
        }
    }
}

pub(super) fn eligible<I>(event: &RecognitionEvent<I>) -> bool {
    !event.assisted
        && event.session.completed
        && !event.evaluator_id.trim().is_empty()
        && !event.assessment_version.trim().is_empty()
        && match &event.format {
            AssessmentFormat::IndependentRecall => true,
            AssessmentFormat::ValidatedChoice { validation_id } => !validation_id.trim().is_empty(),
            AssessmentFormat::SupportingOnly => false,
        }
}

pub(super) fn validate<I: super::model::RecognitionIdentity>(
    event: &RecognitionEvent<I>,
) -> Result<i64, EvidenceError> {
    if event.attempt_id.trim().is_empty()
        || event.session.session_id.trim().is_empty()
        || event.timezone_iana.trim().is_empty()
        || !event.character.valid_identity()
    {
        return Err(EvidenceError::InvalidAttempt);
    }
    let day = local_day_number(&event.local_date).map_err(|_| EvidenceError::InvalidCalendar)?;
    if !(-840..=840).contains(&event.timezone_offset_minutes) {
        return Err(EvidenceError::InvalidTime);
    }
    let offset = i64::from(event.timezone_offset_minutes) * 60_000;
    let local_ms = event
        .occurred_at_utc_ms
        .checked_add(offset)
        .ok_or(EvidenceError::InvalidTime)?;
    if local_ms.div_euclid(DAY_MS) != day {
        return Err(EvidenceError::InvalidTime);
    }
    Ok(day)
}
