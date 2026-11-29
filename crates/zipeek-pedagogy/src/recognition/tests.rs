use super::*;
use crate::local_day_number;
use super::evidence::DAY_MS;


    const BASE_DAY: i64 = 20_000;

    fn observation(day: i64, session: usize, ordinal: usize, correct: bool) -> RecognitionEvent {
        let date = {
            let mut year = 2024;
            let mut month = 10;
            let mut day_of_month = 4 + (day - BASE_DAY) as u32;
            while day_of_month > 31 {
                day_of_month -= 31;
                month += 1;
            }
            if month > 12 {
                year += 1;
                month -= 12;
            }
            format!("{year:04}-{month:02}-{day_of_month:02}")
        };
        assert_eq!(local_day_number(&date), Ok(day));
        RecognitionEvent {
            attempt_id: format!("{day}-{session}-{ordinal}"),
            character: '学',
            session: SessionEvidence {
                session_id: format!("{day}-session-{session}"),
                completed: true,
            },
            occurred_at_utc_ms: day * DAY_MS + 12 * 3_600_000 + ordinal as i64 * 1_000,
            timezone_iana: "Etc/UTC".into(),
            timezone_offset_minutes: 0,
            local_date: date,
            mistake_allowance: MistakeAllowance::Strict,
            evaluator_id: "test-assessor".into(),
            assessment_version: "recognition-v1".into(),
            correct,
            assisted: false,
            format: AssessmentFormat::IndependentRecall,
        }
    }

    fn qualifying_day(day: i64) -> Vec<RecognitionEvent> {
        (0..10).map(|i| observation(day, i / 4, i, true)).collect()
    }

    fn state(events: &[RecognitionEvent]) -> RecognitionState {
        project_recognition(
            events,
            events
                .iter()
                .map(|event| event.occurred_at_utc_ms)
                .max()
                .unwrap()
                + 60_000,
        )
        .unwrap()
        .states
        .remove(&'学')
        .unwrap()
    }

    #[test]
    fn ten_across_three_sessions_qualify_once() {
        let result = state(&qualifying_day(BASE_DAY));
        assert_eq!(result.streak_days, 1);
        assert_eq!(result.current_day_status, Some(DailyStatus::Qualified));
        assert_eq!(result.current_day_correct, 10);
    }

    #[test]
    fn two_sessions_and_cap_do_not_qualify() {
        let events: Vec<_> = (0..10)
            .map(|i| observation(BASE_DAY, i / 5, i, true))
            .collect();
        let result = state(&events);
        assert_eq!(result.current_day_correct, 8);
        assert_eq!(result.current_day_status, Some(DailyStatus::InProgress));
    }

    #[test]
    fn seven_successful_consecutive_days_acquire() {
        let events: Vec<_> = (0..7).flat_map(|d| qualifying_day(BASE_DAY + d)).collect();
        let result = state(&events);
        assert_eq!(result.streak_days, 7);
        assert!(result.acquired_at_utc_ms.is_some());
    }

    #[test]
    fn missed_day_resets_streak() {
        let mut events = qualifying_day(BASE_DAY);
        events.extend(qualifying_day(BASE_DAY + 2));
        let result = state(&events);
        assert_eq!(result.streak_days, 1);
    }

    #[test]
    fn exceeding_allowance_fails_and_resets_prior_streak() {
        for (allowance, allowed) in [
            (MistakeAllowance::Strict, 0),
            (MistakeAllowance::One, 1),
            (MistakeAllowance::Two, 2),
        ] {
            let mut events = qualifying_day(BASE_DAY);
            for i in 0..=allowed {
                let mut failure = observation(BASE_DAY + 1, 0, i, false);
                failure.mistake_allowance = allowance;
                events.push(failure);
            }
            events.extend(qualifying_day(BASE_DAY + 1).into_iter().map(|mut e| {
                e.attempt_id = format!("success-{}", e.attempt_id);
                e.mistake_allowance = allowance;
                e
            }));
            let result = state(&events);
            assert_eq!(result.streak_days, 0);
            assert_eq!(result.current_day_status, Some(DailyStatus::Failed));
        }
    }

    #[test]
    fn lock_prevents_later_mistakes_from_invalidating_day() {
        let mut events = qualifying_day(BASE_DAY);
        events.push(observation(BASE_DAY, 3, 11, false));
        let result = state(&events);
        assert_eq!(result.current_day_status, Some(DailyStatus::Qualified));
        assert_eq!(result.current_day_mistakes, 0);
    }

    #[test]
    fn same_attempt_retry_is_idempotent_but_conflict_is_rejected() {
        let mut events = qualifying_day(BASE_DAY);
        events.push(events[0].clone());
        assert_eq!(state(&events).current_day_correct, 10);
        let mut conflicting = events[0].clone();
        conflicting.correct = false;
        events.push(conflicting);
        assert!(matches!(
            project_recognition(&events, (BASE_DAY + 20) * DAY_MS),
            Err(EvidenceError::ConflictingDuplicate(_))
        ));
    }

    #[test]
    fn supporting_and_assisted_attempts_do_not_qualify() {
        let mut events = qualifying_day(BASE_DAY);
        events[0].assisted = true;
        events[1].format = AssessmentFormat::SupportingOnly;
        let result = state(&events);
        assert_eq!(result.current_day_correct, 8);
        assert_eq!(result.current_day_status, Some(DailyStatus::InProgress));
    }

    #[test]
    fn retention_can_fall_without_revoking_acquisition() {
        let mut events: Vec<_> = (0..7).flat_map(|d| qualifying_day(BASE_DAY + d)).collect();
        events.push(observation(BASE_DAY + 8, 0, 0, false));
        let result = state(&events);
        assert!(result.acquired_at_utc_ms.is_some());
        assert!(result.needs_review);
    }

    #[test]
    fn qualification_waits_for_full_twenty_four_hours() {
        let mut events = qualifying_day(BASE_DAY);
        let previous_end = events.last().unwrap().occurred_at_utc_ms;
        let mut early = qualifying_day(BASE_DAY + 1);
        for event in &mut early {
            event.occurred_at_utc_ms -= 60_000;
        }
        events.extend(early);
        let result = state(&events);
        assert_eq!(result.streak_days, 1);
        assert_eq!(result.current_day_status, Some(DailyStatus::InProgress));
        assert_eq!(result.current_day_correct, 10);
        let mut eligible = observation(BASE_DAY + 1, 3, 11, true);
        eligible.occurred_at_utc_ms = previous_end + DAY_MS;
        events.push(eligible);
        assert_eq!(state(&events).streak_days, 2);
    }

    #[test]
    fn daily_policy_is_frozen_and_can_change_on_following_day() {
        let mut events = qualifying_day(BASE_DAY);
        let mut following = qualifying_day(BASE_DAY + 1);
        for event in &mut following {
            event.mistake_allowance = MistakeAllowance::One;
        }
        events.extend(following);
        assert_eq!(state(&events).streak_days, 2);
        events[10].mistake_allowance = MistakeAllowance::Two;
        assert_eq!(
            project_recognition(&events, (BASE_DAY + 2) * DAY_MS),
            Err(EvidenceError::InconsistentDayPolicy)
        );
    }

    #[test]
    fn one_allowed_mistake_still_needs_ten_successes() {
        let mut events = qualifying_day(BASE_DAY);
        for event in &mut events {
            event.mistake_allowance = MistakeAllowance::One;
        }
        let mut wrong = observation(BASE_DAY, 0, 10, false);
        wrong.mistake_allowance = MistakeAllowance::One;
        wrong.occurred_at_utc_ms -= 90_000;
        events.push(wrong);
        let result = state(&events);
        assert_eq!(result.current_day_status, Some(DailyStatus::Qualified));
        assert_eq!(result.current_day_mistakes, 1);
    }

    #[test]
    fn replay_order_does_not_change_projection() {
        let mut events: Vec<_> = (0..7).flat_map(|d| qualifying_day(BASE_DAY + d)).collect();
        let reference = state(&events);
        events.reverse();
        assert_eq!(state(&events), reference);
    }

    #[test]
    fn independent_characters_have_independent_streaks() {
        let mut events = qualifying_day(BASE_DAY);
        let mut other = qualifying_day(BASE_DAY);
        for event in &mut other {
            event.character = '水';
            event.attempt_id = format!("water-{}", event.attempt_id);
        }
        other.push({
            let mut failure = observation(BASE_DAY, 3, 11, false);
            failure.character = '水';
            failure.attempt_id = "water-failure".into();
            failure.occurred_at_utc_ms -= 60_000;
            failure
        });
        events.extend(other);
        let projection = project_recognition(&events, (BASE_DAY + 1) * DAY_MS).unwrap();
        assert_eq!(projection.states[&'学'].streak_days, 1);
        assert_eq!(projection.states[&'水'].streak_days, 0);
    }

    #[test]
    fn validated_choice_counts_but_unvalidated_choice_does_not() {
        let mut events = qualifying_day(BASE_DAY);
        events[0].format = AssessmentFormat::ValidatedChoice {
            validation_id: "v1-proof".into(),
        };
        events[1].format = AssessmentFormat::ValidatedChoice {
            validation_id: String::new(),
        };
        let result = state(&events);
        assert_eq!(result.current_day_correct, 9);
        assert_eq!(result.current_day_status, Some(DailyStatus::InProgress));
    }

    #[test]
    fn day_summaries_explain_why_qualification_is_pending() {
        let events: Vec<_> = (0..8)
            .map(|i| observation(BASE_DAY, i / 4, i, true))
            .collect();
        let projection = project_recognition(&events, (BASE_DAY + 1) * DAY_MS).unwrap();
        assert_eq!(projection.days.len(), 1);
        let summary = &projection.days[0];
        assert_eq!(summary.valid_correct, 8);
        assert_eq!(summary.credited_sessions, 2);
        assert_eq!(summary.status, DailyStatus::InProgress);
        assert!(summary.qualified_at_utc_ms.is_none());
    }

    #[test]
    fn subsequent_success_restores_retention_without_losing_award() {
        let mut events: Vec<_> = (0..7).flat_map(|d| qualifying_day(BASE_DAY + d)).collect();
        events.push(observation(BASE_DAY + 8, 0, 0, false));
        events.push(observation(BASE_DAY + 8, 1, 1, true));
        let state = state(&events);
        assert!(state.acquired_at_utc_ms.is_some());
        assert!(!state.needs_review);
    }

    #[test]
    fn malformed_dates_are_rejected() {
        let mut event = observation(BASE_DAY, 0, 0, true);
        event.local_date = "2024-02-30".into();
        assert_eq!(
            project_recognition(&[event], (BASE_DAY + 20) * DAY_MS),
            Err(EvidenceError::InvalidCalendar)
        );
    }
