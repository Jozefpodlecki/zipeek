pub use zipeek_pedagogy::learning::games::*;
pub(crate) trait RandomDraws {
    fn range(&mut self, upper: u64) -> u64;
}

struct GameTuning {
    min_rounds: u16,
    extra_rounds: u16,
    seconds_per_round: u16,
    success_probability: u32,
    hint_probability: u32,
}

fn tuning(style: GameStyle) -> GameTuning {
    match style {
        GameStyle::Recall => GameTuning {
            min_rounds: 6,
            extra_rounds: 9,
            seconds_per_round: 18,
            success_probability: 52,
            hint_probability: 8,
        },
        GameStyle::Listening => GameTuning {
            min_rounds: 5,
            extra_rounds: 8,
            seconds_per_round: 24,
            success_probability: 43,
            hint_probability: 13,
        },
        GameStyle::Construction => GameTuning {
            min_rounds: 4,
            extra_rounds: 7,
            seconds_per_round: 42,
            success_probability: 40,
            hint_probability: 24,
        },
        GameStyle::Exploration => GameTuning {
            min_rounds: 5,
            extra_rounds: 8,
            seconds_per_round: 32,
            success_probability: 58,
            hint_probability: 16,
        },
    }
}

fn simulate_outcomes(
    draws: &mut impl RandomDraws,
    exposure: usize,
    tuning: &GameTuning,
) -> Vec<RoundOutcome> {
    let rounds = tuning.min_rounds + draws.range(u64::from(tuning.extra_rounds)) as u16;
    let skill = (exposure as u32).saturating_mul(4).min(29);
    (0..rounds)
        .map(|_| {
            let correct =
                draws.range(100) < u64::from((tuning.success_probability + skill).min(96));
            let hints_used = u8::from(draws.range(100) < u64::from(tuning.hint_probability));
            let elapsed_seconds =
                tuning.seconds_per_round + draws.range(u64::from(tuning.seconds_per_round)) as u16;
            RoundOutcome {
                correct,
                failed_attempts: u8::from(!correct),
                hints_used,
                elapsed_seconds,
            }
        })
        .collect()
}

pub(crate) fn simulate(game: Game, draws: &mut impl RandomDraws, exposure: usize) -> GameResult {
    let style = match game {
        Game::IconPairs => GameStyle::Recall,
        Game::ProvinceQuest => GameStyle::Exploration,
        Game::TimeWeaver => GameStyle::Recall,
        Game::ToneDetective => GameStyle::Listening,
        Game::CloudMatch => GameStyle::Recall,
        Game::Crosswords => GameStyle::Construction,
        Game::ClassifierMarket => GameStyle::Recall,
        Game::ListeningNavigator => GameStyle::Listening,
        Game::SentenceRelay => GameStyle::Construction,
        Game::MarketBargain => GameStyle::Exploration,
        Game::RadicalForge => GameStyle::Construction,
        Game::DialogueQuest => GameStyle::Exploration,
    };
    let outcomes = simulate_outcomes(draws, exposure, &tuning(style));
    let elapsed_seconds = outcomes
        .iter()
        .map(|round| u32::from(round.elapsed_seconds))
        .sum();
    let completed = outcomes.iter().any(|round| round.correct) && draws.range(100) < 90;
    let summary = GameSummary {
        elapsed_seconds: Some(elapsed_seconds),
        completed,
    };
    match game {
        Game::IconPairs => GameResult::IconPairs(IconPairsResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let icon_index = draws.range(2048) as u32;
                    let matched_icon_index = if outcome.correct {
                        icon_index
                    } else {
                        (icon_index + 1) % 2048
                    };
                    IconPairsRound {
                        outcome,
                        icon_index,
                        matched_icon_index,
                    }
                })
                .collect(),
        }),
        Game::ProvinceQuest => GameResult::ProvinceQuest(ProvinceQuestResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let province_index = draws.range(34) as u8;
                    let selected_province_index = if outcome.correct {
                        province_index
                    } else {
                        (province_index + 1) % 34
                    };
                    ProvinceQuestRound {
                        outcome,
                        province_index,
                        selected_province_index,
                    }
                })
                .collect(),
        }),
        Game::TimeWeaver => GameResult::TimeWeaver(TimeWeaverResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let target_hour = draws.range(24) as u8;
                    let target_minute = (draws.range(12) * 5) as u8;
                    let submitted_hour = if outcome.correct {
                        target_hour
                    } else {
                        (target_hour + 1) % 24
                    };
                    let submitted_minute = target_minute;
                    TimeWeaverRound {
                        outcome,
                        target_hour,
                        target_minute,
                        submitted_hour,
                        submitted_minute,
                    }
                })
                .collect(),
        }),
        Game::ToneDetective => GameResult::ToneDetective(ToneDetectiveResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let syllable_index = draws.range(512) as u32;
                    let target_tone = 1 + draws.range(5) as u8;
                    let selected_tone = if outcome.correct {
                        target_tone
                    } else {
                        target_tone % 5 + 1
                    };
                    let replays = draws.range(4) as u8;
                    ToneDetectiveRound {
                        outcome,
                        syllable_index,
                        target_tone,
                        selected_tone,
                        replays,
                    }
                })
                .collect(),
        }),
        Game::CloudMatch => GameResult::CloudMatch(CloudMatchResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let vocabulary_index = draws.range(4096) as u32;
                    let selected_match_index = if outcome.correct {
                        vocabulary_index
                    } else {
                        (vocabulary_index + 1) % 4096
                    };
                    CloudMatchRound {
                        outcome,
                        vocabulary_index,
                        selected_match_index,
                    }
                })
                .collect(),
        }),
        Game::Crosswords => GameResult::Crosswords(CrosswordsResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let clue_index = draws.range(2048) as u32;
                    let target_length = 2 + draws.range(5) as u8;
                    let filled_cells = if outcome.correct {
                        target_length
                    } else {
                        target_length - 1
                    };
                    CrosswordsRound {
                        outcome,
                        clue_index,
                        target_length,
                        filled_cells,
                    }
                })
                .collect(),
        }),
        Game::ClassifierMarket => GameResult::ClassifierMarket(ClassifierMarketResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let noun_index = draws.range(2048) as u32;
                    let expected_classifier_index = draws.range(128) as u16;
                    let selected_classifier_index = if outcome.correct {
                        expected_classifier_index
                    } else {
                        (expected_classifier_index + 1) % 128
                    };
                    ClassifierMarketRound {
                        outcome,
                        noun_index,
                        expected_classifier_index,
                        selected_classifier_index,
                    }
                })
                .collect(),
        }),
        Game::ListeningNavigator => GameResult::ListeningNavigator(ListeningNavigatorResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let audio_prompt_index = draws.range(2048) as u32;
                    let target_option = draws.range(4) as u8;
                    let selected_option = if outcome.correct {
                        target_option
                    } else {
                        (target_option + 1) % 4
                    };
                    let replays = draws.range(4) as u8;
                    ListeningNavigatorRound {
                        outcome,
                        audio_prompt_index,
                        target_option,
                        selected_option,
                        replays,
                    }
                })
                .collect(),
        }),
        Game::SentenceRelay => GameResult::SentenceRelay(SentenceRelayResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let sentence_index = draws.range(2048) as u32;
                    let required_tokens = 3 + draws.range(7) as u8;
                    let correctly_placed_tokens = if outcome.correct {
                        required_tokens
                    } else {
                        required_tokens - 1
                    };
                    SentenceRelayRound {
                        outcome,
                        sentence_index,
                        required_tokens,
                        correctly_placed_tokens,
                    }
                })
                .collect(),
        }),
        Game::MarketBargain => GameResult::MarketBargain(MarketBargainResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let offer_index = draws.range(2048) as u32;
                    let asking_price = 10 + draws.range(190) as u16;
                    let offered_price = if outcome.correct {
                        asking_price
                    } else {
                        asking_price.saturating_sub(1)
                    };
                    let accepted = outcome.correct;
                    MarketBargainRound {
                        outcome,
                        offer_index,
                        asking_price,
                        offered_price,
                        accepted,
                    }
                })
                .collect(),
        }),
        Game::RadicalForge => GameResult::RadicalForge(RadicalForgeResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let character_index = draws.range(4096) as u32;
                    let expected_radical_index = 1 + draws.range(214) as u16;
                    let selected_radical_index = if outcome.correct {
                        expected_radical_index
                    } else {
                        expected_radical_index % 214 + 1
                    };
                    let construction_attempts = 1 + draws.range(3) as u8;
                    RadicalForgeRound {
                        outcome,
                        character_index,
                        expected_radical_index,
                        selected_radical_index,
                        construction_attempts,
                    }
                })
                .collect(),
        }),
        Game::DialogueQuest => GameResult::DialogueQuest(DialogueQuestResult {
            summary,
            rounds: outcomes
                .into_iter()
                .map(|outcome| {
                    let dialogue_index = draws.range(2048) as u32;
                    let expected_response_index = draws.range(4) as u8;
                    let selected_response_index = if outcome.correct {
                        expected_response_index
                    } else {
                        (expected_response_index + 1) % 4
                    };
                    DialogueQuestRound {
                        outcome,
                        dialogue_index,
                        expected_response_index,
                        selected_response_index,
                    }
                })
                .collect(),
        }),
    }
}

#[cfg(test)]
mod tests {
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
}
