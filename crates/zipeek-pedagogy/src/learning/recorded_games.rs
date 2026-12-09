use super::games::{Game, GameSummary};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum IconPairOutcome {
    Matched,
    Assisted,
    Failed,
}

impl IconPairOutcome {
    pub const fn successful(self) -> bool {
        matches!(self, Self::Matched | Self::Assisted)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IconPairObservation {
    pub hanzi: String,
    pub pinyin: String,
    pub icon_key: String,
    pub dictionary_id: Option<i32>,
    pub outcome: IconPairOutcome,
    pub mistakes: usize,
}

impl IconPairObservation {
    fn valid(&self, simulated: bool) -> bool {
        let valid_text = |value: &str| {
            !value.trim().is_empty() && value.len() <= 4096 && !value.chars().any(char::is_control)
        };
        valid_text(&self.hanzi)
            && valid_text(&self.pinyin)
            && valid_text(&self.icon_key)
            && self.dictionary_id.is_none_or(|id| id > 0)
            && (self.outcome == IconPairOutcome::Matched
                || self.mistakes > 0
                || (simulated && self.outcome == IconPairOutcome::Assisted))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "game", content = "details", rename_all = "snake_case")]
pub enum RecordedGameDetails {
    IconPairs {
        words: Vec<String>,
        matched_pairs: usize,
        pair_attempts: usize,
    },
    IconPairsObservations {
        pairs: Vec<IconPairObservation>,
    },
    SimulatedIconPairsObservations {
        pairs: Vec<IconPairObservation>,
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
            Self::IconPairs { .. }
            | Self::IconPairsObservations { .. }
            | Self::SimulatedIconPairsObservations { .. } => Game::IconPairs,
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
            Self::IconPairsObservations { pairs }
            | Self::SimulatedIconPairsObservations { pairs } => pairs.len(),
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
            Self::IconPairsObservations { pairs }
            | Self::SimulatedIconPairsObservations { pairs } => pairs
                .iter()
                .filter(|pair| pair.outcome.successful())
                .count(),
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
            Self::IconPairsObservations { pairs }
            | Self::SimulatedIconPairsObservations { pairs } => {
                let simulated = matches!(self, Self::SimulatedIconPairsObservations { .. });
                let mut words = BTreeSet::new();
                let mut icons = BTreeSet::new();
                (if simulated {
                    (6..=14).contains(&pairs.len())
                } else {
                    matches!(pairs.len(), 4 | 6 | 8 | 12)
                }) && pairs.iter().all(|pair| {
                    pair.valid(simulated)
                        && words.insert(pair.hanzi.as_str())
                        && icons.insert(pair.icon_key.as_str())
                }) && pairs
                    .iter()
                    .try_fold(0usize, |total, pair| {
                        total
                            .checked_add(pair.mistakes)?
                            .checked_add(usize::from(pair.outcome.successful()))
                    })
                    .is_some()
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

#[cfg(test)]
mod tests {
    use super::{IconPairObservation, IconPairOutcome, RecordedGameDetails, RecordedGameResult};
    use crate::learning::games::{Game, GameResult, GameSummary};

    fn observations() -> Vec<IconPairObservation> {
        [
            ("船", "chuán", "sailboat", IconPairOutcome::Matched, 0),
            ("龙", "lóng", "dragon", IconPairOutcome::Assisted, 2),
            ("热", "rè", "thermometer", IconPairOutcome::Failed, 3),
            ("旗", "qí", "flag", IconPairOutcome::Matched, 1),
        ]
        .into_iter()
        .map(
            |(hanzi, pinyin, icon, outcome, mistakes)| IconPairObservation {
                hanzi: hanzi.to_owned(),
                pinyin: pinyin.to_owned(),
                icon_key: format!("fixture:{icon}"),
                dictionary_id: None,
                outcome,
                mistakes,
            },
        )
        .collect()
    }

    #[test]
    fn detailed_game_evidence_round_trips_with_original_outcomes() {
        let result = GameResult::Recorded(RecordedGameResult {
            summary: GameSummary {
                elapsed_seconds: Some(10),
                completed: true,
            },
            details: RecordedGameDetails::IconPairsObservations {
                pairs: observations(),
            },
        });
        assert!(result.is_valid());
        assert_eq!(result.game(), Game::IconPairs);
        assert_eq!(result.round_count(), 4);
        assert_eq!(result.correct_rounds(), 3);
        let json = serde_json::to_string(&result).unwrap();
        let restored: GameResult = serde_json::from_str(&json).unwrap();
        assert_eq!(restored, result);
    }

    #[test]
    fn invalid_observations_are_rejected() {
        let valid = |pairs| RecordedGameDetails::IconPairsObservations { pairs }.valid();
        assert!(valid(observations()));
        assert!(!valid(Vec::new()));
        let mut pairs = observations();
        pairs[2].mistakes = 0;
        assert!(!valid(pairs));
        let mut pairs = observations();
        pairs[2].icon_key = pairs[0].icon_key.clone();
        assert!(!valid(pairs));
        let mut pairs = observations();
        pairs[2].hanzi = pairs[0].hanzi.clone();
        assert!(!valid(pairs));
        let mut pairs = observations();
        pairs[0].dictionary_id = Some(0);
        assert!(!valid(pairs));
        let mut pairs = observations();
        pairs[0].mistakes = usize::MAX;
        assert!(!valid(pairs));
    }

    #[test]
    fn synthetic_pairs_preserve_zero_mistake_assistance_and_require_simulator_source() {
        use crate::learning::{
            EVIDENCE_VERSION, EventId, LearningEvent, LearningEventKind, LearningTime,
            RecordingSource,
        };
        let mut pairs = observations();
        pairs[1].mistakes = 0;
        for (hanzi, pinyin, icon) in [("水", "shuǐ", "water"), ("火", "huǒ", "fire")] {
            pairs.push(IconPairObservation {
                hanzi: hanzi.into(),
                pinyin: pinyin.into(),
                icon_key: icon.into(),
                dictionary_id: None,
                outcome: IconPairOutcome::Matched,
                mistakes: 0,
            });
        }
        let result = GameResult::Recorded(RecordedGameResult {
            summary: GameSummary {
                elapsed_seconds: Some(60),
                completed: true,
            },
            details: RecordedGameDetails::SimulatedIconPairsObservations { pairs },
        });
        assert!(result.is_valid());
        assert_eq!(result.round_count(), 6);
        assert_eq!(result.correct_rounds(), 5);
        let mut event = LearningEvent {
            version: EVIDENCE_VERSION,
            practice_session_id: None,
            id: EventId("sim-pairs-fixture".into()),
            started_at_ms: None,
            completed_at: LearningTime {
                utc_ms: 86_400_000,
                local_date: "1970-01-02".into(),
                timezone_iana: "UTC".into(),
                offset_minutes: 0,
            },
            source: RecordingSource::Simulator,
            recognition_policy: Default::default(),
            context: None,
            activity: LearningEventKind::Game(result),
        };
        assert!(event.validate().is_ok());
        event.source = RecordingSource::Learner;
        assert!(event.validate().is_err());
    }

    #[test]
    fn aggregate_evidence_does_not_claim_per_pair_outcomes() {
        let details = RecordedGameDetails::IconPairs {
            words: vec!["船".to_owned(), "龙".to_owned()],
            matched_pairs: 1,
            pair_attempts: 3,
        };
        let restored: RecordedGameDetails =
            serde_json::from_str(&serde_json::to_string(&details).unwrap()).unwrap();
        assert_eq!(restored, details);
        assert_eq!(restored.correct_rounds(), 1);
    }
}
