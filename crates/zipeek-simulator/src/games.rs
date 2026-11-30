use super::catalog::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameStyle {
    Recall,
    Listening,
    Construction,
    Exploration,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameResult {
    pub game: Game,
    pub style: GameStyle,
    pub rounds: u16,
    pub correct_rounds: u16,
    pub failed_attempts: u16,
    pub hints_used: u16,
    pub elapsed_seconds: u32,
    pub completed: bool,
}

impl GameResult {
    pub fn accuracy_percent(&self) -> u8 {
        if self.rounds == 0 {
            return 0;
        }
        (u32::from(self.correct_rounds) * 100 / u32::from(self.rounds)) as u8
    }

    pub fn is_valid(&self) -> bool {
        self.rounds > 0
            && self.correct_rounds <= self.rounds
            && self.elapsed_seconds > 0
            && self.failed_attempts <= self.rounds.saturating_mul(3)
            && self.hints_used <= self.rounds
            && self.style == style_for(self.game)
            && (!self.completed || self.correct_rounds > 0)
    }
}

trait GameBehavior {
    const STYLE: GameStyle;
    const MIN_ROUNDS: u16;
    const ADDITIONAL_ROUNDS: u16;
    const SECONDS_PER_ROUND: u32;
    const BASE_SUCCESS: u32;
    const HINT_PROBABILITY: u32;

    fn simulate(game: Game, draws: &mut impl RandomDraws, exposure: usize) -> GameResult {
        let rounds = Self::MIN_ROUNDS + draws.range(u64::from(Self::ADDITIONAL_ROUNDS)) as u16;
        let skill = (exposure as u32).saturating_mul(4).min(29);
        let mut correct_rounds = 0;
        let mut failed_attempts = 0;
        let mut hints_used = 0;
        for _ in 0..rounds {
            if draws.range(100) < u64::from((Self::BASE_SUCCESS + skill).min(96)) {
                correct_rounds += 1;
            } else {
                failed_attempts += 1;
            }
            if draws.range(100) < u64::from(Self::HINT_PROBABILITY) {
                hints_used += 1;
            }
        }
        let duration_variation = draws.range(u64::from(Self::SECONDS_PER_ROUND)) as u32;
        GameResult {
            game,
            style: Self::STYLE,
            rounds,
            correct_rounds,
            failed_attempts,
            hints_used,
            elapsed_seconds: u32::from(rounds) * Self::SECONDS_PER_ROUND + duration_variation,
            completed: correct_rounds > 0 && draws.range(100) < 90,
        }
    }
}

struct RecallGame;
struct ListeningGame;
struct ConstructionGame;
struct ExplorationGame;

impl GameBehavior for RecallGame {
    const STYLE: GameStyle = GameStyle::Recall;
    const MIN_ROUNDS: u16 = 6;
    const ADDITIONAL_ROUNDS: u16 = 9;
    const SECONDS_PER_ROUND: u32 = 18;
    const BASE_SUCCESS: u32 = 52;
    const HINT_PROBABILITY: u32 = 8;
}

impl GameBehavior for ListeningGame {
    const STYLE: GameStyle = GameStyle::Listening;
    const MIN_ROUNDS: u16 = 5;
    const ADDITIONAL_ROUNDS: u16 = 8;
    const SECONDS_PER_ROUND: u32 = 24;
    const BASE_SUCCESS: u32 = 43;
    const HINT_PROBABILITY: u32 = 13;
}

impl GameBehavior for ConstructionGame {
    const STYLE: GameStyle = GameStyle::Construction;
    const MIN_ROUNDS: u16 = 4;
    const ADDITIONAL_ROUNDS: u16 = 7;
    const SECONDS_PER_ROUND: u32 = 42;
    const BASE_SUCCESS: u32 = 40;
    const HINT_PROBABILITY: u32 = 24;
}

impl GameBehavior for ExplorationGame {
    const STYLE: GameStyle = GameStyle::Exploration;
    const MIN_ROUNDS: u16 = 5;
    const ADDITIONAL_ROUNDS: u16 = 8;
    const SECONDS_PER_ROUND: u32 = 32;
    const BASE_SUCCESS: u32 = 58;
    const HINT_PROBABILITY: u32 = 16;
}

pub(crate) trait RandomDraws {
    fn range(&mut self, upper: u64) -> u64;
}

fn style_for(game: Game) -> GameStyle {
    match game {
        Game::IconPairs | Game::CloudMatch | Game::ClassifierMarket | Game::TimeWeaver => GameStyle::Recall,
        Game::ToneDetective | Game::ListeningNavigator => GameStyle::Listening,
        Game::Crosswords | Game::RadicalForge | Game::SentenceRelay => GameStyle::Construction,
        Game::ProvinceQuest | Game::MarketBargain | Game::DialogueQuest => GameStyle::Exploration,
    }
}

pub(crate) fn simulate(game: Game, rng: &mut impl RandomDraws, exposure: usize) -> GameResult {
    match game {
        Game::IconPairs | Game::CloudMatch | Game::ClassifierMarket | Game::TimeWeaver => {
            RecallGame::simulate(game, rng, exposure)
        }
        Game::ToneDetective | Game::ListeningNavigator => {
            ListeningGame::simulate(game, rng, exposure)
        }
        Game::Crosswords | Game::RadicalForge | Game::SentenceRelay => {
            ConstructionGame::simulate(game, rng, exposure)
        }
        Game::ProvinceQuest | Game::MarketBargain | Game::DialogueQuest => {
            ExplorationGame::simulate(game, rng, exposure)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::GAMES;

    struct Sequence(u64);

    impl RandomDraws for Sequence {
        fn range(&mut self, upper: u64) -> u64 {
            self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            if upper == 0 { 0 } else { self.0 % upper }
        }
    }

    #[test]
    fn every_registered_game_has_a_valid_simulated_result() {
        for game in GAMES {
            let result = simulate(game, &mut Sequence(711), 3);
            assert!(result.is_valid(), "{}", game.slug());
            assert_eq!(result.game, game);
        }
    }

    #[test]
    fn game_outcomes_are_seed_deterministic() {
        for game in GAMES {
            assert_eq!(simulate(game, &mut Sequence(711), 6), simulate(game, &mut Sequence(711), 6));
        }
    }

    #[test]
    fn all_game_styles_are_represented() {
        let styles = GAMES.into_iter().map(|game| simulate(game, &mut Sequence(1), 0).style)
            .collect::<Vec<_>>();
        assert!(styles.contains(&GameStyle::Recall));
        assert!(styles.contains(&GameStyle::Listening));
        assert!(styles.contains(&GameStyle::Construction));
        assert!(styles.contains(&GameStyle::Exploration));
    }
}
