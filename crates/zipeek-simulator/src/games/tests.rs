use super::*;
use crate::catalog::GAMES;

struct Sequence(u64);

impl RandomDraws for Sequence {
    fn range(&mut self, upper: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        if upper == 0 { 0 } else { self.0 % upper }
    }
}

#[test]
fn every_registered_game_has_a_valid_distinct_result() {
    for game in GAMES {
        let result = simulate(game, &mut Sequence(711), 3);
        assert!(result.is_valid(), "{}", game.slug());
        assert_eq!(result.game(), game);
        assert!(result.round_count() > 0);
    }
}

#[test]
fn game_outcomes_are_seed_deterministic() {
    for game in GAMES {
        assert_eq!(
            simulate(game, &mut Sequence(711), 6),
            simulate(game, &mut Sequence(711), 6)
        );
    }
}

#[test]
fn game_specific_validation_detects_wrong_answer_evidence() {
    let mut result = simulate(Game::ToneDetective, &mut Sequence(711), 0);
    if let GameResult::ToneDetective(ref mut session) = result {
        session.rounds[0].outcome.correct = !session.rounds[0].outcome.correct;
    }
    assert!(!result.is_valid());
}

#[test]
fn game_specific_validation_detects_missing_round_time() {
    let mut result = simulate(Game::RadicalForge, &mut Sequence(711), 0);
    if let GameResult::RadicalForge(ref mut session) = result {
        session.rounds[0].outcome.elapsed_seconds = 0;
    }
    assert!(!result.is_valid());
}
