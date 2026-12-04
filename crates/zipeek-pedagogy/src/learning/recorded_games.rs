use super::games::{Game, GameSummary};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "game", content = "details", rename_all = "snake_case")]
pub enum RecordedGameDetails {
    IconPairs {
        words: Vec<String>,
        matched_pairs: usize,
        pair_attempts: usize,
    },
    ProvinceQuest {
        region_ids: Vec<String>,
        correct: usize,
        answered: usize,
    },
    TimeWeaver {
        questions: usize,
        correct: usize,
        mode: String,
    },
    ToneDetective {
        questions: usize,
        correct: usize,
        missed_tones: Vec<(String, u8)>,
    },
    CloudMatch {
        matched_pairs: usize,
        score: u32,
        mistakes: u32,
        timed_out_waves: u32,
        best_combo: u32,
    },
    Crosswords {
        words: Vec<String>,
        filled_cells: usize,
        total_cells: usize,
        mistakes: u32,
    },
    ClassifierMarket {
        question_indices: Vec<usize>,
        mistakes: u32,
    },
    ListeningNavigator {
        direction_indices: Vec<usize>,
        mistakes: u32,
        final_position: (i8, i8),
    },
    SentenceRelay {
        sentences: Vec<String>,
        mistakes: u32,
    },
    MarketBargain {
        questions: usize,
        correct: usize,
        mistakes: u32,
        difficulty: String,
        support: String,
    },
    RadicalForge {
        characters: Vec<String>,
        mistakes: u32,
    },
    DialogueQuest {
        prompts: Vec<String>,
        mistakes: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedGameResult {
    pub summary: GameSummary,
    pub details: RecordedGameDetails,
}

impl RecordedGameDetails {
    pub const fn game(&self) -> Game {
        match self {
            Self::IconPairs { .. } => Game::IconPairs,
            Self::ProvinceQuest { .. } => Game::ProvinceQuest,
            Self::TimeWeaver { .. } => Game::TimeWeaver,
            Self::ToneDetective { .. } => Game::ToneDetective,
            Self::CloudMatch { .. } => Game::CloudMatch,
            Self::Crosswords { .. } => Game::Crosswords,
            Self::ClassifierMarket { .. } => Game::ClassifierMarket,
            Self::ListeningNavigator { .. } => Game::ListeningNavigator,
            Self::SentenceRelay { .. } => Game::SentenceRelay,
            Self::MarketBargain { .. } => Game::MarketBargain,
            Self::RadicalForge { .. } => Game::RadicalForge,
            Self::DialogueQuest { .. } => Game::DialogueQuest,
        }
    }

    pub fn round_count(&self) -> usize {
        match self {
            Self::IconPairs { words, .. } | Self::Crosswords { words, .. } => words.len(),
            Self::ProvinceQuest { answered, .. } => *answered,
            Self::TimeWeaver { questions, .. }
            | Self::ToneDetective { questions, .. }
            | Self::MarketBargain { questions, .. } => *questions,
            Self::CloudMatch { matched_pairs, .. } => *matched_pairs,
            Self::ClassifierMarket {
                question_indices, ..
            } => question_indices.len(),
            Self::ListeningNavigator {
                direction_indices, ..
            } => direction_indices.len(),
            Self::SentenceRelay { sentences, .. } => sentences.len(),
            Self::RadicalForge { characters, .. } => characters.len(),
            Self::DialogueQuest { prompts, .. } => prompts.len(),
        }
    }

    pub fn correct_rounds(&self) -> usize {
        match self {
            Self::IconPairs { matched_pairs, .. } => *matched_pairs,
            Self::ProvinceQuest { correct, .. }
            | Self::TimeWeaver { correct, .. }
            | Self::ToneDetective { correct, .. }
            | Self::MarketBargain { correct, .. } => *correct,
            _ => self.round_count(),
        }
    }

    pub fn valid(&self) -> bool {
        let count = self.round_count();
        if count > 10_000 || self.correct_rounds() > count {
            return false;
        }
        let valid_texts = |values: &[String]| {
            values.len() <= 10_000
                && values.iter().all(|value| {
                    !value.trim().is_empty()
                        && value.len() <= 4096
                        && !value.chars().any(char::is_control)
                })
        };
        match self {
            Self::IconPairs {
                words,
                matched_pairs,
                pair_attempts,
            } => {
                valid_texts(words)
                    && *matched_pairs <= words.len()
                    && pair_attempts >= matched_pairs
            }
            Self::ProvinceQuest {
                region_ids,
                answered,
                ..
            } => valid_texts(region_ids) && *answered <= region_ids.len(),
            Self::TimeWeaver { mode, .. } => !mode.is_empty(),
            Self::ToneDetective {
                missed_tones,
                questions,
                correct,
            } => {
                missed_tones.len() == questions - correct
                    && missed_tones
                        .iter()
                        .all(|(syllable, tone)| !syllable.is_empty() && (1..=4).contains(tone))
            }
            Self::CloudMatch { .. } => true,
            Self::Crosswords {
                words,
                filled_cells,
                total_cells,
                ..
            } => valid_texts(words) && filled_cells <= total_cells,
            Self::ClassifierMarket {
                question_indices, ..
            } => !question_indices.is_empty(),
            Self::ListeningNavigator {
                direction_indices,
                final_position,
                ..
            } => {
                !direction_indices.is_empty()
                    && (0..=2).contains(&final_position.0)
                    && (0..=2).contains(&final_position.1)
            }
            Self::SentenceRelay { sentences, .. } => {
                valid_texts(sentences) && !sentences.is_empty()
            }
            Self::MarketBargain {
                difficulty,
                support,
                ..
            } => !difficulty.is_empty() && !support.is_empty(),
            Self::RadicalForge { characters, .. } => {
                valid_texts(characters) && !characters.is_empty()
            }
            Self::DialogueQuest { prompts, .. } => valid_texts(prompts) && !prompts.is_empty(),
        }
    }
}
