use serde::{Deserialize, Serialize};
use zipeek_pedagogy::learning::games::{Game, GameResult};
use zipeek_pedagogy::learning::recorded_games::{IconPairOutcome, RecordedGameDetails};
use zipeek_pedagogy::learning::{
    LearningEvent, LearningEventKind, LearningTime, MAX_ATTEMPTS, MAX_TIMESTAMP_MS, RecordingError,
};

pub const MAX_HISTORY_SUMMARY_BYTES: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HistoryActivitySummary {
    Practice {
        attempts: usize,
        incremental: bool,
    },
    Game {
        game: Game,
        rounds: usize,
        correct: usize,
        details: GameListDetails,
    },
    StudySet {
        title: String,
        items: usize,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GameListDetails {
    Aggregate,
    IconPairs {
        matched: usize,
        assisted: usize,
        failed: usize,
    },
    CloudMatch {
        matched_pairs: usize,
        score: u32,
        mistakes: u32,
    },
    Crosswords {
        filled_cells: usize,
        total_cells: usize,
        mistakes: u32,
    },
    Mistakes {
        mistakes: u32,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistorySummary {
    pub completed_at: LearningTime,
    pub elapsed_seconds: Option<u64>,
    pub activity: HistoryActivitySummary,
}

impl HistorySummary {
    pub fn from_event(event: &LearningEvent) -> Self {
        let elapsed_seconds = match &event.activity {
            LearningEventKind::Game(result) => result.summary().elapsed_seconds.map(u64::from),
            _ => event.started_at_ms.and_then(|start| {
                event
                    .completed_at
                    .utc_ms
                    .checked_sub(start)
                    .and_then(|elapsed| u64::try_from(elapsed / 1000).ok())
            }),
        }
        .filter(|seconds| *seconds != 0);
        let activity = match &event.activity {
            LearningEventKind::Practice { attempts } => HistoryActivitySummary::Practice {
                attempts: attempts.len(),
                incremental: event.practice_session_id.is_some(),
            },
            LearningEventKind::Game(result) => HistoryActivitySummary::Game {
                game: result.game(),
                rounds: result.round_count(),
                correct: result.correct_rounds(),
                details: GameListDetails::from_result(result),
            },
            LearningEventKind::StudySet(set) => HistoryActivitySummary::StudySet {
                title: set.title.clone(),
                items: set.items.len(),
            },
        };
        Self {
            completed_at: event.completed_at.clone(),
            elapsed_seconds,
            activity,
        }
    }

    pub fn encode(&self) -> Result<String, RecordingError> {
        let summary = serde_json::to_string(self)
            .map_err(|error| RecordingError::Serialization(error.to_string()))?;
        if summary.len() > MAX_HISTORY_SUMMARY_BYTES {
            return Err(RecordingError::TooLarge);
        }
        Ok(summary)
    }

    pub fn decode(summary: &str) -> Result<Self, String> {
        if summary.len() > MAX_HISTORY_SUMMARY_BYTES {
            return Err("History summary exceeds its size limit".into());
        }
        let value: Self = serde_json::from_str(summary).map_err(|error| error.to_string())?;
        value
            .completed_at
            .validate()
            .map_err(|error| error.to_string())?;
        if value
            .elapsed_seconds
            .is_some_and(|seconds| seconds == 0 || seconds > (MAX_TIMESTAMP_MS / 1000) as u64)
            || !value.activity.valid()
        {
            return Err("Invalid history summary".into());
        }
        Ok(value)
    }
}

impl HistoryActivitySummary {
    pub const fn kind(&self) -> &'static str {
        match self {
            Self::Practice { .. } => "practice",
            Self::Game { .. } => "game",
            Self::StudySet { .. } => "study_set",
        }
    }

    fn valid(&self) -> bool {
        match self {
            Self::Practice {
                attempts,
                incremental,
            } => (1..=MAX_ATTEMPTS).contains(attempts) && (!incremental || *attempts == 1),
            Self::Game {
                game,
                rounds,
                correct,
                details,
            } => *rounds <= 10_000 && correct <= rounds && details.valid(*game, *rounds, *correct),
            Self::StudySet { title, items } => {
                !title.trim().is_empty() && title.chars().count() <= 80 && (1..=100).contains(items)
            }
        }
    }
}

impl GameListDetails {
    fn from_result(result: &GameResult) -> Self {
        let GameResult::Recorded(recorded) = result else {
            return Self::Aggregate;
        };
        match &recorded.details {
            RecordedGameDetails::IconPairsObservations { pairs }
            | RecordedGameDetails::SimulatedIconPairsObservations { pairs } => {
                let mut matched = 0;
                let mut assisted = 0;
                let mut failed = 0;
                for pair in pairs {
                    match pair.outcome {
                        IconPairOutcome::Matched => matched += 1,
                        IconPairOutcome::Assisted => assisted += 1,
                        IconPairOutcome::Failed => failed += 1,
                    }
                }
                Self::IconPairs {
                    matched,
                    assisted,
                    failed,
                }
            }
            RecordedGameDetails::CloudMatch {
                matched_pairs,
                score,
                mistakes,
                ..
            } => Self::CloudMatch {
                matched_pairs: *matched_pairs,
                score: *score,
                mistakes: *mistakes,
            },
            RecordedGameDetails::Crosswords {
                filled_cells,
                total_cells,
                mistakes,
                ..
            } => Self::Crosswords {
                filled_cells: *filled_cells,
                total_cells: *total_cells,
                mistakes: *mistakes,
            },
            RecordedGameDetails::ClassifierMarket { mistakes, .. }
            | RecordedGameDetails::ListeningNavigator { mistakes, .. }
            | RecordedGameDetails::SentenceRelay { mistakes, .. }
            | RecordedGameDetails::RadicalForge { mistakes, .. }
            | RecordedGameDetails::DialogueQuest { mistakes, .. } => Self::Mistakes {
                mistakes: *mistakes,
            },
            _ => Self::Aggregate,
        }
    }

    fn valid(&self, game: Game, rounds: usize, correct: usize) -> bool {
        match self {
            Self::Aggregate => true,
            Self::IconPairs {
                matched,
                assisted,
                failed,
            } => {
                game == Game::IconPairs
                    && matched.checked_add(*assisted) == Some(correct)
                    && correct.checked_add(*failed) == Some(rounds)
            }
            Self::CloudMatch { .. } => game == Game::CloudMatch,
            Self::Crosswords {
                filled_cells,
                total_cells,
                ..
            } => game == Game::Crosswords && filled_cells <= total_cells,
            Self::Mistakes { .. } => matches!(
                game,
                Game::ClassifierMarket
                    | Game::ListeningNavigator
                    | Game::SentenceRelay
                    | Game::RadicalForge
                    | Game::DialogueQuest
            ),
        }
    }
}
