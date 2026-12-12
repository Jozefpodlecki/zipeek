use super::super::catalog;
use super::super::catalog::{EXERCISES, Exercise};
use super::*;
use crate::cancellation::CancellationToken;
use crate::catalog::{ActivityPolicy, GrammarPolicy, RadicalPolicy, VocabularyPolicy};
use crate::error::{ScenarioBuildError, ScenarioConfigError};
use crate::games::GameResult;
use crate::scheduling::rehearsal;
use chrono::{DateTime, TimeZone, Utc};
use std::collections::BTreeSet;

fn end() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 30, 23, 59, 0)
        .single()
        .unwrap()
}

#[test]
fn exact_targets_and_qualifying_sessions_are_verified() {
    let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
    assert_eq!(scenario.stage_counts.iter().sum::<usize>(), 300);
    assert_eq!(scenario.word_stage_counts.iter().sum::<usize>(), 400);
    assert_eq!(
        scenario.correct_recognitions,
        10 * (scenario
            .stage_counts
            .iter()
            .enumerate()
            .map(|(index, count)| (index + 1) * count)
            .sum::<usize>()
            + scenario
                .word_stage_counts
                .iter()
                .enumerate()
                .map(|(index, count)| (index + 1) * count)
                .sum::<usize>())
    );
    verify(&scenario).unwrap();
}

#[test]
fn identical_configuration_and_clock_produce_identical_history() {
    let configuration = ScenarioConfiguration::default();
    let first = generate(configuration, end()).unwrap();
    let second = generate(configuration, end()).unwrap();
    assert_eq!(first.sessions, second.sessions);
}

#[test]
fn grammar_and_radical_observations_span_distinct_days() {
    let configuration = ScenarioConfiguration {
        vocabulary_items: 0,
        hanzi_items: 0,
        radical_items: 25,
        grammar_items: 25,
        ..ScenarioConfiguration::default()
    };
    let scenario = generate(configuration, end()).unwrap();
    let distinct_days = |subject, index| {
        scenario
            .sessions
            .iter()
            .filter_map(|session| {
                let SimulatedActivity::Practice(attempts) = &session.activity else {
                    return None;
                };
                attempts
                    .iter()
                    .any(|attempt| attempt.subject == subject && attempt.item_index == index)
                    .then_some(session.completed_at.date_naive())
            })
            .collect::<BTreeSet<_>>()
    };
    assert!((0..25).any(|index| distinct_days(LearningSubject::Radical, index).len() > 1));
    assert!((0..25).any(|index| distinct_days(LearningSubject::Grammar, index).len() > 1));
    verify(&scenario).unwrap();
}

#[test]
fn repeated_practice_preserves_exact_recognition_targets_and_seeded_base_events() {
    let baseline = ScenarioConfiguration {
        vocabulary_items: 6,
        hanzi_items: 6,
        radical_items: 3,
        grammar_items: 6,
        ..ScenarioConfiguration::default()
    };
    let base = generate(baseline, end()).unwrap();
    let config = ScenarioConfiguration {
        repeated_practice: true,
        ..baseline
    };
    let repeated = generate(config, end()).unwrap();
    assert_eq!(repeated, generate(config, end()).unwrap());
    assert_eq!(repeated.stage_counts, base.stage_counts);
    assert_eq!(repeated.word_stage_counts, base.word_stage_counts);
    assert_eq!(repeated.correct_recognitions, base.correct_recognitions);
    let original = repeated
        .sessions
        .iter()
        .filter(|session| match &session.activity {
            SimulatedActivity::Practice(attempts) => attempts
                .iter()
                .all(|attempt| attempt.synthetic_context.is_none()),
            SimulatedActivity::Game(_) => true,
        })
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!(original, base.sessions);
    assert!(base.knowledge_preview.is_none());
    let preview = repeated.knowledge_preview.as_ref().unwrap();
    assert_eq!(preview.rows.len(), 3);
    for row in &preview.rows {
        assert_eq!(row.items_by_chunks.iter().sum::<usize>(), 6);
        assert!(row.attempts > row.successes);
        assert!(row.successes > 0);
    }
    for session in &repeated.sessions {
        if let SimulatedActivity::Practice(attempts) = &session.activity {
            if attempts
                .iter()
                .any(|attempt| attempt.synthetic_context.is_some())
            {
                assert!(attempts.len() <= rehearsal::SESSION_ATTEMPT_LIMIT);
                assert!(
                    attempts
                        .iter()
                        .all(|attempt| !attempt.qualifying_recognition)
                );
            }
        }
    }
    verify(&repeated).unwrap();
}

#[test]
fn repeated_practice_rejects_unbounded_targets() {
    let config = ScenarioConfiguration {
        repeated_practice: true,
        vocabulary_items: 4000,
        hanzi_items: 4000,
        ..ScenarioConfiguration::default()
    };
    assert_eq!(
        config.validate(),
        Err(ScenarioConfigError::EventLimitExceeded)
    );
}

#[test]
fn game_history_is_not_perturbed_by_recognition_targets() {
    let baseline = ScenarioConfiguration::default();
    let changed = ScenarioConfiguration {
        hanzi_items: 90,
        vocabulary_items: 200,
        stage_weights: [60, 20, 10, 5, 3, 1, 1],
        ..baseline
    };
    let games = |configuration| {
        generate(configuration, end())
            .unwrap()
            .sessions
            .into_iter()
            .filter(|session| matches!(session.activity, SimulatedActivity::Game(_)))
            .collect::<Vec<_>>()
    };
    assert_eq!(games(baseline), games(changed));
}

#[test]
fn large_exact_target_is_not_reduced_to_a_random_approximation() {
    let configuration = ScenarioConfiguration {
        vocabulary_items: 4000,
        hanzi_items: 0,
        radical_items: 0,
        grammar_items: 0,
        stage_weights: [100, 0, 0, 0, 0, 0, 0],
        ..ScenarioConfiguration::default()
    };
    let scenario = generate(configuration, end()).unwrap();
    assert_eq!(scenario.word_stage_counts, [4000, 0, 0, 0, 0, 0, 0]);
    assert_eq!(scenario.correct_recognitions, 40_000);
}

#[test]
fn game_visits_have_typed_valid_rounds_and_outcomes() {
    let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
    let results = scenario
        .sessions
        .iter()
        .filter_map(|session| {
            if let SimulatedActivity::Game(result) = &session.activity {
                Some(result)
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(results.len(), scenario.game_visits);
    assert!(!results.is_empty());
    assert!(results.iter().all(|result| result.is_valid()));
}

#[test]
fn projection_rejects_invalid_game_result() {
    let mut scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
    let result = scenario
        .sessions
        .iter_mut()
        .find_map(|session| {
            if let SimulatedActivity::Game(GameResult::IconPairs(result)) = &mut session.activity {
                Some(result)
            } else {
                None
            }
        })
        .unwrap();
    result.summary.elapsed_seconds = Some(0);
    assert_eq!(
        verify(&scenario),
        Err(ScenarioBuildError::InvalidGameResult)
    );
}

#[test]
fn generated_game_ids_are_registered() {
    for game in catalog::GAMES {
        assert!(super::super::catalog::Game::from_slug(game.slug()).is_some());
    }
}

#[test]
fn advance_reports_progress_and_respects_cancellation() {
    let mut builder = ScenarioBuilder::new(ScenarioConfiguration::default(), end()).unwrap();
    let cancellation = CancellationToken::default();
    let first = builder
        .advance(
            &cancellation,
            AdvanceOptions {
                operation_budget: 3,
            },
        )
        .unwrap();
    assert_eq!(first.processed, 3);
    assert!(!first.finished);
    assert_eq!(first.completed_work, 3);
    assert!(first.total_work > first.completed_work);
    assert_eq!(first.percentage(35), 0);

    cancellation.cancel();
    assert_eq!(
        builder.advance(&cancellation, AdvanceOptions::default()),
        Err(ScenarioBuildError::Cancelled),
    );
}

#[test]
fn one_month_is_supported() {
    assert!(
        ScenarioConfiguration {
            months: 1,
            ..ScenarioConfiguration::default()
        }
        .validate()
        .is_ok()
    );
}

#[test]
fn configuration_reports_structured_error() {
    let configuration = ScenarioConfiguration {
        months: 0,
        ..ScenarioConfiguration::default()
    };
    assert_eq!(
        configuration.validate(),
        Err(ScenarioConfigError::InvalidMonths { months: 0 }),
    );
}

#[test]
fn custom_session_spacing_preserves_qualifying_stages() {
    let configuration = ScenarioConfiguration {
        session_spacing_hours: 3,
        revisit_min_days: 2,
        revisit_max_days: 5,
        repeated_practice: true,
        vocabulary_items: 6,
        hanzi_items: 6,
        radical_items: 3,
        grammar_items: 6,
        ..ScenarioConfiguration::default()
    };
    let scenario = generate(configuration, end()).unwrap();
    assert_eq!(scenario, generate(configuration, end()).unwrap());
    verify(&scenario).unwrap();
    assert_eq!(
        ScenarioConfiguration {
            revisit_min_days: 6,
            revisit_max_days: 5,
            ..configuration
        }
        .validate(),
        Err(ScenarioConfigError::InvalidTiming)
    );
}

#[test]
fn invalid_configurations_fail_without_partial_output() {
    let mut configuration = ScenarioConfiguration::default();
    configuration.stage_weights = [20; 7];
    assert!(generate(configuration, end()).is_err());
    configuration = ScenarioConfiguration::default();
    configuration.radical_items = 215;
    assert!(generate(configuration, end()).is_err());
}
#[test]
fn nonqualifying_observations_match_their_subject_policy() {
    let scenario = generate(ScenarioConfiguration::default(), end()).unwrap();
    let mut grammar = 0;
    let mut radicals = 0;
    for session in &scenario.sessions {
        if let SimulatedActivity::Practice(attempts) = &session.activity {
            for attempt in attempts {
                if attempt.qualifying_recognition {
                    continue;
                }
                let exercise =
                    super::super::catalog::Exercise::from_slug(attempt.exercise_id).unwrap();
                match attempt.subject {
                    LearningSubject::Grammar => {
                        assert!(GrammarPolicy::supports(exercise));
                        grammar += 1;
                    }
                    LearningSubject::Radical => {
                        assert!(RadicalPolicy::supports(exercise));
                        radicals += 1;
                    }
                    LearningSubject::Vocabulary => {
                        assert!(VocabularyPolicy::supports(exercise));
                    }
                    LearningSubject::Hanzi => {}
                }
            }
        }
    }
    assert!(grammar > 0);
    assert!(radicals > 0);
}

#[test]
fn disabling_all_grammar_activities_rejects_grammar_target() {
    let mut configuration = ScenarioConfiguration::default();
    for (exercise, weight) in EXERCISES
        .iter()
        .zip(configuration.activity_distribution.exercises.iter_mut())
    {
        if GrammarPolicy::supports(*exercise) {
            *weight = 0;
        }
    }
    assert!(
        configuration
            .activity_distribution
            .exercises
            .iter()
            .any(|weight| *weight > 0)
    );
    assert_eq!(
        configuration.validate(),
        Err(ScenarioConfigError::NoExercisesForSubject { subject: "grammar" }),
    );
    assert!(EXERCISES.contains(&Exercise::Matching));
}
