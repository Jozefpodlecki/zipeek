use zipeek_pedagogy::learning::games::{
    ClassifierMarketResult, ClassifierMarketRound, CloudMatchResult, CloudMatchRound,
    CrosswordsResult, CrosswordsRound, DialogueQuestResult, DialogueQuestRound, Game,
    GameResult, GameStyle, GameSummary, IconPairsResult, IconPairsRound,
    ListeningNavigatorResult, ListeningNavigatorRound, MarketBargainResult, MarketBargainRound,
    ProvinceQuestResult, ProvinceQuestRound, RadicalForgeResult, RadicalForgeRound,
    SentenceRelayResult, SentenceRelayRound, TimeWeaverResult, TimeWeaverRound,
    ToneDetectiveResult, ToneDetectiveRound,
};
use super::RandomDraws;
use super::outcomes::{simulate_outcomes, tuning};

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
