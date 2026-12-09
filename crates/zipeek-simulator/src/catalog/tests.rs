use super::*;
use std::collections::BTreeSet;

#[test]
fn all_exercise_ids_are_distinct_and_registered() {
    let ids: BTreeSet<_> = EXERCISES.iter().map(|exercise| exercise.slug()).collect();
    assert_eq!(ids.len(), EXERCISES.len());
    assert!(
        EXERCISES
            .iter()
            .filter(|exercise| exercise.can_credit_recognition())
            .all(|exercise| matches!(exercise, Exercise::Matching | Exercise::MultipleChoice))
    );
    assert!(
        EXERCISES
            .iter()
            .all(|exercise| Exercise::from_slug(exercise.slug()) == Some(*exercise))
    );
    assert!(Exercise::from_slug("unknown").is_none());
}

#[test]
fn every_game_id_round_trips_through_the_route() {
    for game in GAMES {
        assert_eq!(Game::from_slug(game.slug()), Some(game));
    }
}

#[test]
fn recognition_selection_uses_activity_identity_not_positions() {
    let mut distribution = ActivityDistribution::default();
    distribution.exercises.fill(0);
    distribution.exercises[2] = 100;
    assert_eq!(distribution.recognition_weight(), 0);
    distribution.exercises[0] = 3;
    distribution.exercises[1] = 7;
    assert_eq!(distribution.recognition_weight(), 10);
    for draw in 0..10 {
        let selected = distribution.choose_recognition(draw);
        assert!(selected.can_credit_recognition());
        assert_eq!(
            selected,
            if draw < 3 {
                Exercise::Matching
            } else {
                Exercise::MultipleChoice
            }
        );
    }
}

#[test]
fn weighted_choice_does_not_select_zero_weight_activity() {
    let mut distribution = ActivityDistribution {
        exercises: [0; EXERCISES.len()],
        games: [0; GAMES.len()],
    };
    distribution.exercises[2] = 100;
    distribution.games[7] = 10;
    for draw in 0..100 {
        assert_eq!(distribution.choose_exercise(draw), Exercise::Type);
        assert_eq!(
            distribution.choose_game(draw),
            Some(Game::ListeningNavigator)
        );
    }
}
#[test]
fn subject_policies_exclude_incompatible_exercises() {
    assert!(GrammarPolicy::supports(Exercise::FillBlank));
    assert!(!GrammarPolicy::supports(Exercise::WriteHanzi));
    assert!(HanziPolicy::supports(Exercise::WriteHanzi));
    assert!(!HanziPolicy::supports(Exercise::SentenceTranslation));
    assert!(RadicalPolicy::supports(Exercise::CharacterHunt));
    assert!(!RadicalPolicy::supports(Exercise::AudioDictation));
}

#[test]
fn weighted_subject_selection_respects_enabled_weights() {
    let mut distribution = ActivityDistribution::default();
    distribution.exercises.fill(0);
    distribution.exercises[EXERCISES
        .iter()
        .position(|exercise| *exercise == Exercise::FillBlank)
        .unwrap()] = 7;
    distribution.exercises[EXERCISES
        .iter()
        .position(|exercise| *exercise == Exercise::WriteHanzi)
        .unwrap()] = 9;
    assert_eq!(
        distribution.choose_for::<GrammarPolicy>(0),
        Some(Exercise::FillBlank)
    );
    assert_eq!(
        distribution.choose_for::<HanziPolicy>(0),
        Some(Exercise::WriteHanzi)
    );
    assert_eq!(distribution.choose_for::<RadicalPolicy>(0), None);
}

#[test]
fn practice_success_improves_with_exposure_and_has_a_ceiling() {
    assert!(GrammarPolicy::success_threshold(0) < GrammarPolicy::success_threshold(3));
    assert_eq!(GrammarPolicy::success_threshold(usize::MAX), 88);
    assert_eq!(HanziPolicy::success_threshold(usize::MAX), 90);
}
