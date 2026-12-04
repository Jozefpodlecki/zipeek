use super::recorded_games::RecordedGameResult;
use serde::{Deserialize, Serialize};
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Game {
    IconPairs,
    ProvinceQuest,
    TimeWeaver,
    ToneDetective,
    CloudMatch,
    Crosswords,
    ClassifierMarket,
    ListeningNavigator,
    SentenceRelay,
    MarketBargain,
    RadicalForge,
    DialogueQuest,
}

impl Game {
    pub const fn slug(self) -> &'static str {
        match self {
            Self::IconPairs => "icon-pairs",
            Self::ProvinceQuest => "province-quest",
            Self::TimeWeaver => "time-weaver",
            Self::ToneDetective => "tone-detective",
            Self::CloudMatch => "cloud-match",
            Self::Crosswords => "crosswords",
            Self::ClassifierMarket => "classifier-market",
            Self::ListeningNavigator => "listening-navigator",
            Self::SentenceRelay => "sentence-relay",
            Self::MarketBargain => "market-bargain",
            Self::RadicalForge => "radical-forge",
            Self::DialogueQuest => "dialogue-quest",
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::IconPairs => "Icon Pairs",
            Self::ProvinceQuest => "China Map Challenge",
            Self::TimeWeaver => "Time Weaver",
            Self::ToneDetective => "Tone Detective",
            Self::CloudMatch => "Cloud Match",
            Self::Crosswords => "Hanzi Crosswords",
            Self::ClassifierMarket => "Classifier Market",
            Self::ListeningNavigator => "Listening Navigator",
            Self::SentenceRelay => "Sentence Relay",
            Self::MarketBargain => "Market Bargain",
            Self::RadicalForge => "Radical Forge",
            Self::DialogueQuest => "Dialogue Quest",
        }
    }

    pub fn from_slug(slug: &str) -> Option<Self> {
        GAMES.iter().copied().find(|game| game.slug() == slug)
    }
}

pub const GAMES: [Game; 12] = [
    Game::IconPairs,
    Game::ProvinceQuest,
    Game::TimeWeaver,
    Game::ToneDetective,
    Game::CloudMatch,
    Game::Crosswords,
    Game::ClassifierMarket,
    Game::ListeningNavigator,
    Game::SentenceRelay,
    Game::MarketBargain,
    Game::RadicalForge,
    Game::DialogueQuest,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameStyle {
    Recall,
    Listening,
    Construction,
    Exploration,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoundOutcome {
    pub correct: bool,
    pub failed_attempts: u8,
    pub hints_used: u8,
    pub elapsed_seconds: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GameSummary {
    pub elapsed_seconds: Option<u32>,
    pub completed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconPairsRound {
    pub outcome: RoundOutcome,
    pub icon_index: u32,
    pub matched_icon_index: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct IconPairsResult {
    pub summary: GameSummary,
    pub rounds: Vec<IconPairsRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvinceQuestRound {
    pub outcome: RoundOutcome,
    pub province_index: u8,
    pub selected_province_index: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProvinceQuestResult {
    pub summary: GameSummary,
    pub rounds: Vec<ProvinceQuestRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWeaverRound {
    pub outcome: RoundOutcome,
    pub target_hour: u8,
    pub target_minute: u8,
    pub submitted_hour: u8,
    pub submitted_minute: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeWeaverResult {
    pub summary: GameSummary,
    pub rounds: Vec<TimeWeaverRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToneDetectiveRound {
    pub outcome: RoundOutcome,
    pub syllable_index: u32,
    pub target_tone: u8,
    pub selected_tone: u8,
    pub replays: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ToneDetectiveResult {
    pub summary: GameSummary,
    pub rounds: Vec<ToneDetectiveRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudMatchRound {
    pub outcome: RoundOutcome,
    pub vocabulary_index: u32,
    pub selected_match_index: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloudMatchResult {
    pub summary: GameSummary,
    pub rounds: Vec<CloudMatchRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrosswordsRound {
    pub outcome: RoundOutcome,
    pub clue_index: u32,
    pub target_length: u8,
    pub filled_cells: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrosswordsResult {
    pub summary: GameSummary,
    pub rounds: Vec<CrosswordsRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifierMarketRound {
    pub outcome: RoundOutcome,
    pub noun_index: u32,
    pub expected_classifier_index: u16,
    pub selected_classifier_index: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClassifierMarketResult {
    pub summary: GameSummary,
    pub rounds: Vec<ClassifierMarketRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListeningNavigatorRound {
    pub outcome: RoundOutcome,
    pub audio_prompt_index: u32,
    pub target_option: u8,
    pub selected_option: u8,
    pub replays: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListeningNavigatorResult {
    pub summary: GameSummary,
    pub rounds: Vec<ListeningNavigatorRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceRelayRound {
    pub outcome: RoundOutcome,
    pub sentence_index: u32,
    pub required_tokens: u8,
    pub correctly_placed_tokens: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceRelayResult {
    pub summary: GameSummary,
    pub rounds: Vec<SentenceRelayRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketBargainRound {
    pub outcome: RoundOutcome,
    pub offer_index: u32,
    pub asking_price: u16,
    pub offered_price: u16,
    pub accepted: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketBargainResult {
    pub summary: GameSummary,
    pub rounds: Vec<MarketBargainRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadicalForgeRound {
    pub outcome: RoundOutcome,
    pub character_index: u32,
    pub expected_radical_index: u16,
    pub selected_radical_index: u16,
    pub construction_attempts: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadicalForgeResult {
    pub summary: GameSummary,
    pub rounds: Vec<RadicalForgeRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueQuestRound {
    pub outcome: RoundOutcome,
    pub dialogue_index: u32,
    pub expected_response_index: u8,
    pub selected_response_index: u8,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DialogueQuestResult {
    pub summary: GameSummary,
    pub rounds: Vec<DialogueQuestRound>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum GameResult {
    Recorded(RecordedGameResult),
    IconPairs(IconPairsResult),
    ProvinceQuest(ProvinceQuestResult),
    TimeWeaver(TimeWeaverResult),
    ToneDetective(ToneDetectiveResult),
    CloudMatch(CloudMatchResult),
    Crosswords(CrosswordsResult),
    ClassifierMarket(ClassifierMarketResult),
    ListeningNavigator(ListeningNavigatorResult),
    SentenceRelay(SentenceRelayResult),
    MarketBargain(MarketBargainResult),
    RadicalForge(RadicalForgeResult),
    DialogueQuest(DialogueQuestResult),
}

impl GameResult {
    pub fn game(&self) -> Game {
        match self {
            Self::Recorded(result) => result.details.game(),
            Self::IconPairs(_) => Game::IconPairs,
            Self::ProvinceQuest(_) => Game::ProvinceQuest,
            Self::TimeWeaver(_) => Game::TimeWeaver,
            Self::ToneDetective(_) => Game::ToneDetective,
            Self::CloudMatch(_) => Game::CloudMatch,
            Self::Crosswords(_) => Game::Crosswords,
            Self::ClassifierMarket(_) => Game::ClassifierMarket,
            Self::ListeningNavigator(_) => Game::ListeningNavigator,
            Self::SentenceRelay(_) => Game::SentenceRelay,
            Self::MarketBargain(_) => Game::MarketBargain,
            Self::RadicalForge(_) => Game::RadicalForge,
            Self::DialogueQuest(_) => Game::DialogueQuest,
        }
    }

    pub fn style(&self) -> GameStyle {
        match self.game() {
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
        }
    }

    pub fn summary(&self) -> &GameSummary {
        match self {
            Self::Recorded(result) => &result.summary,
            Self::IconPairs(result) => &result.summary,
            Self::ProvinceQuest(result) => &result.summary,
            Self::TimeWeaver(result) => &result.summary,
            Self::ToneDetective(result) => &result.summary,
            Self::CloudMatch(result) => &result.summary,
            Self::Crosswords(result) => &result.summary,
            Self::ClassifierMarket(result) => &result.summary,
            Self::ListeningNavigator(result) => &result.summary,
            Self::SentenceRelay(result) => &result.summary,
            Self::MarketBargain(result) => &result.summary,
            Self::RadicalForge(result) => &result.summary,
            Self::DialogueQuest(result) => &result.summary,
        }
    }

    pub fn round_count(&self) -> usize {
        match self {
            Self::Recorded(result) => result.details.round_count(),
            Self::IconPairs(result) => result.rounds.len(),
            Self::ProvinceQuest(result) => result.rounds.len(),
            Self::TimeWeaver(result) => result.rounds.len(),
            Self::ToneDetective(result) => result.rounds.len(),
            Self::CloudMatch(result) => result.rounds.len(),
            Self::Crosswords(result) => result.rounds.len(),
            Self::ClassifierMarket(result) => result.rounds.len(),
            Self::ListeningNavigator(result) => result.rounds.len(),
            Self::SentenceRelay(result) => result.rounds.len(),
            Self::MarketBargain(result) => result.rounds.len(),
            Self::RadicalForge(result) => result.rounds.len(),
            Self::DialogueQuest(result) => result.rounds.len(),
        }
    }

    pub fn correct_rounds(&self) -> usize {
        match self {
            Self::Recorded(result) => result.details.correct_rounds(),
            Self::IconPairs(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::ProvinceQuest(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::TimeWeaver(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::ToneDetective(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::CloudMatch(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::Crosswords(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::ClassifierMarket(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::ListeningNavigator(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::SentenceRelay(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::MarketBargain(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::RadicalForge(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
            Self::DialogueQuest(result) => result
                .rounds
                .iter()
                .filter(|round| round.outcome.correct)
                .count(),
        }
    }

    pub fn accuracy_percent(&self) -> u8 {
        let count = self.round_count();
        if count == 0 {
            0
        } else {
            (self.correct_rounds() * 100 / count) as u8
        }
    }

    pub fn is_valid(&self) -> bool {
        if let Self::Recorded(result) = self {
            return result.summary.elapsed_seconds != Some(0) && result.details.valid();
        }
        let rounds = self.round_count();
        let summary = self.summary();
        if rounds == 0
            || rounds > 64
            || summary.elapsed_seconds.is_none_or(|value| value == 0)
            || (summary.completed && self.correct_rounds() == 0)
        {
            return false;
        }
        let (elapsed, valid) = match self {
            Self::Recorded(result) => (
                result.summary.elapsed_seconds.unwrap_or(0),
                result.details.valid(),
            ),
            Self::IconPairs(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct == (round.matched_icon_index == round.icon_index))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::ProvinceQuest(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.province_index == round.selected_province_index))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::TimeWeaver(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.target_hour == round.submitted_hour
                            && round.target_minute == round.submitted_minute))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::ToneDetective(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.target_tone == round.selected_tone
                            && (1..=5).contains(&round.target_tone)
                            && round.replays <= 3))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::CloudMatch(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.vocabulary_index == round.selected_match_index))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::Crosswords(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.filled_cells == round.target_length
                            && (2..=6).contains(&round.target_length)))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::ClassifierMarket(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.expected_classifier_index == round.selected_classifier_index))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::ListeningNavigator(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.target_option == round.selected_option
                            && round.target_option < 4
                            && round.replays <= 3))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::SentenceRelay(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.required_tokens == round.correctly_placed_tokens
                            && (3..=9).contains(&round.required_tokens)))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::MarketBargain(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.accepted
                            && round.offered_price == round.asking_price
                            && round.asking_price >= 10))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::RadicalForge(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.expected_radical_index == round.selected_radical_index
                            && (1..=214).contains(&round.expected_radical_index)
                            && (1..=3).contains(&round.construction_attempts)))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
            Self::DialogueQuest(result) => (
                result
                    .rounds
                    .iter()
                    .map(|round| u32::from(round.outcome.elapsed_seconds))
                    .sum::<u32>(),
                result.rounds.iter().all(|round| {
                    (round.outcome.correct
                        == (round.expected_response_index == round.selected_response_index
                            && round.expected_response_index < 4))
                        && round.outcome.elapsed_seconds > 0
                        && round.outcome.failed_attempts <= 3
                        && round.outcome.hints_used <= 1
                }),
            ),
        };
        valid && Some(elapsed) == summary.elapsed_seconds
    }
}
