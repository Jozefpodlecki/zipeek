pub use super::activity::{ActivityBucket, ActivityTimeline};
pub use super::recognition::{RecognitionBucket, RecognitionDistribution};
use serde::Deserialize;
use zipeek_pedagogy::learning::LearningEvent;

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Overview {
    pub sessions: usize,
    pub attempts: usize,
    pub assessed: usize,
    pub correct: usize,
    pub active_days: usize,
    pub games: usize,
    pub study_sets: usize,
    pub items: usize,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ItemRow {
    pub domain: String,
    pub item_id: String,
    pub label: String,
    pub observations: usize,
    pub correct: usize,
    pub mistakes: usize,
    pub assisted: usize,
    pub last_seen_ms: f64,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SkillRow {
    pub name: String,
    pub observations: usize,
    pub correct: usize,
    pub items: usize,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct GameRow {
    pub name: String,
    pub sessions: usize,
    pub rounds: usize,
    pub correct: usize,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ExerciseRow {
    pub name: String,
    pub attempts: usize,
    pub assessed: usize,
    pub correct: usize,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct RecognitionRow {
    pub domain: String,
    pub item_id: String,
    pub stage: usize,
    pub acquired: bool,
    pub needs_review: bool,
    pub last_qualified_day: Option<String>,
    pub current_correct: usize,
    pub projected_at_ms: f64,
    pub interrupted: bool,
}
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct StudySetRow {
    pub set_id: String,
    pub title: String,
    pub set_kind: String,
    pub item_count: usize,
    pub completed_at_ms: f64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionPayload {
    pub page: PageMetadata,
    pub overview: Overview,
    pub activity: ActivityTimeline,
    pub items: Vec<ItemRow>,
    pub skills: Vec<SkillRow>,
    pub games: Vec<GameRow>,
    pub exercises: Vec<ExerciseRow>,
    pub recognition: RecognitionDistribution,
    pub recognition_items: Vec<RecognitionRow>,
    pub sets: Vec<StudySetRow>,
    pub history: Vec<LearningEvent>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageMetadata {
    pub visible: usize,
    pub has_next: bool,
}
