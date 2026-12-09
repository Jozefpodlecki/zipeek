use chrono::{DateTime, Utc};

use crate::games::GameResult;
use crate::reporting::KnowledgePreview;
use super::configuration::ScenarioConfiguration;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LearningSubject {
    Vocabulary,
    Hanzi,
    Radical,
    Grammar,
}

impl LearningSubject {
    pub fn label(self) -> &'static str {
        match self {
            Self::Vocabulary => "vocabulary",
            Self::Hanzi => "hanzi",
            Self::Radical => "radical",
            Self::Grammar => "grammar",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatedAttempt {
    pub subject: LearningSubject,
    pub item_index: usize,
    pub exercise_id: &'static str,
    pub correct: bool,
    pub qualifying_recognition: bool,
    pub synthetic_context: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SimulatedActivity {
    Practice(Vec<SimulatedAttempt>),
    Game(GameResult),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimulatedSession {
    pub completed_at: DateTime<Utc>,
    pub activity: SimulatedActivity,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scenario {
    pub configuration: ScenarioConfiguration,
    pub sessions: Vec<SimulatedSession>,
    pub stage_counts: [usize; 7],
    pub word_stage_counts: [usize; 7],
    pub earliest: DateTime<Utc>,
    pub latest: DateTime<Utc>,
    pub correct_recognitions: usize,
    pub failed_attempts: usize,
    pub game_visits: usize,
    pub knowledge_preview: Option<KnowledgePreview>,
}
