use super::model::RecognitionIdentity;
use std::collections::{BTreeMap, HashMap, HashSet};

use super::evidence::{DAY_MS, DayRecord, eligible, validate};
use super::model::{
    DailyStatus, DaySummary, EvidenceError, MistakeAllowance, RecognitionEvent,
    RecognitionProjection, RecognitionState,
};

pub fn project_recognition<I: RecognitionIdentity>(
    events: &[RecognitionEvent<I>],
    as_of_utc_ms: i64,
) -> Result<RecognitionProjection<I>, EvidenceError> {
    let mut distinct = HashMap::<&str, &RecognitionEvent<I>>::new();
    let mut day_policies = BTreeMap::<(I, i64), MistakeAllowance>::new();
    for event in events {
        let day = validate(event)?;
        match day_policies.insert((event.character.clone(), day), event.mistake_allowance) {
            Some(previous) if previous != event.mistake_allowance => {
                return Err(EvidenceError::InconsistentDayPolicy);
            }
            _ => {}
        }
        if event.occurred_at_utc_ms > as_of_utc_ms {
            return Err(EvidenceError::FutureEvidence);
        }
        match distinct.get(event.attempt_id.as_str()) {
            Some(previous) if *previous != event => {
                return Err(EvidenceError::ConflictingDuplicate(
                    event.attempt_id.clone(),
                ));
            }
            Some(_) => {}
            None => {
                distinct.insert(&event.attempt_id, event);
            }
        }
    }
    let mut ordered: Vec<_> = distinct.into_values().collect();
    ordered.sort_by(|a, b| {
        (a.occurred_at_utc_ms, &a.attempt_id).cmp(&(b.occurred_at_utc_ms, &b.attempt_id))
    });

    let mut states = BTreeMap::<I, RecognitionState<I>>::new();
    let mut grouped = BTreeMap::<I, BTreeMap<i64, Vec<&RecognitionEvent<I>>>>::new();
    let mut supporting_attempts = 0;
    let mut day_summaries = Vec::new();
    for event in ordered.iter().copied() {
        states
            .entry(event.character.clone())
            .or_insert_with(|| RecognitionState {
                character: event.character.clone(),
                streak_days: 0,
                acquired_at_utc_ms: None,
                needs_review: false,
                current_day: None,
                current_day_status: None,
                current_day_correct: 0,
                current_day_mistakes: 0,
            });
        if !eligible(event) {
            supporting_attempts += 1;
            continue;
        }
        let day = validate(event)?;
        grouped
            .entry(event.character.clone())
            .or_default()
            .entry(day)
            .or_default()
            .push(event);
    }

    for (character, days) in grouped {
        let state = states
            .get_mut(&character)
            .expect("recorded character has a state");
        let mut last_qualified_day: Option<i64> = None;
        let mut last_qualified_ms: Option<i64> = None;
        let mut active_policy = None;
        let mut credited_sessions = HashSet::new();
        for (day, day_events) in days {
            if state.acquired_at_utc_ms.is_none()
                && last_qualified_day.is_some_and(|previous| day != previous + 1)
            {
                state.streak_days = 0;
                last_qualified_day = None;
                last_qualified_ms = None;
            }
            let mut record = DayRecord::default();
            for event in &day_events {
                if active_policy != Some(event.policy) {
                    active_policy = Some(event.policy);
                    record = DayRecord::default();
                    if state.acquired_at_utc_ms.is_none() {
                        state.streak_days = 0;
                        last_qualified_day = None;
                        last_qualified_ms = None;
                    }
                }
                record.record(
                    event,
                    event.mistake_allowance,
                    last_qualified_ms.and_then(|at| at.checked_add(event.policy.interval_ms())),
                    &mut credited_sessions,
                );
                if state.acquired_at_utc_ms.is_none()
                    && record.status == Some(DailyStatus::Qualified)
                    && state.streak_days + 1 >= usize::from(event.policy.required_days)
                {
                    state.streak_days += 1;
                    state.acquired_at_utc_ms = record.qualified_at;
                }
            }
            if state.acquired_at_utc_ms.is_none() {
                match record.status {
                    Some(DailyStatus::Failed) => {
                        state.streak_days = 0;
                        last_qualified_day = None;
                        last_qualified_ms = None;
                    }
                    Some(DailyStatus::Qualified) => {
                        state.streak_days += 1;
                        last_qualified_day = Some(day);
                        last_qualified_ms = record.qualified_at;
                    }
                    _ => {}
                }
            }
            let local_date = day_events
                .first()
                .expect("nonempty day events")
                .local_date
                .clone();
            day_summaries.push(DaySummary {
                character: character.clone(),
                local_date: local_date.clone(),
                valid_correct: record.correct,
                mistakes: record.mistakes,
                credited_sessions: record.correct,
                status: record.status.unwrap_or(DailyStatus::InProgress),
                qualified_at_utc_ms: record.qualified_at,
            });
            state.current_day = Some(local_date);
            state.current_day_status = Some(record.status.unwrap_or(DailyStatus::InProgress));
            state.current_day_correct = record.correct;
            state.current_day_mistakes = record.mistakes;
        }
        if state.acquired_at_utc_ms.is_none() {
            let latest_offset = ordered
                .iter()
                .rev()
                .find(|event| event.character == character)
                .map_or(0, |event| i64::from(event.timezone_offset_minutes) * 60_000);
            let as_of_day = as_of_utc_ms
                .saturating_add(latest_offset)
                .div_euclid(DAY_MS);
            if last_qualified_day.is_some_and(|day| as_of_day > day + 1) {
                state.streak_days = 0;
            }
        }
    }
    for event in &ordered {
        if eligible(event) {
            if let Some(state) = states.get_mut(&event.character) {
                if state
                    .acquired_at_utc_ms
                    .is_some_and(|at| event.occurred_at_utc_ms > at)
                {
                    state.needs_review = !event.correct;
                }
            }
        }
    }
    Ok(RecognitionProjection {
        days: day_summaries,
        states,
        accepted_attempts: ordered.len() - supporting_attempts,
        supporting_attempts,
    })
}
