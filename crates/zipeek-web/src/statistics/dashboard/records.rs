pub use super::activity::{ActivityBucket, ActivityTimeline};
pub use super::recognition::{RecognitionBucket, RecognitionDistribution};
use serde::Deserialize;
use std::rc::Rc;
use zipeek_db::{contracts::HistoryRow, learning::history_summary::HistorySummary};
use zipeek_pedagogy::learning::{EventId, LearningEvent, MAX_TIMESTAMP_MS, RecordingSource};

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

#[derive(Clone, Debug, Deserialize)]
pub struct HistoryPageRow {
    pub session_id: String,
    pub cursor_ms: String,
    pub local_day: String,
    pub source: RecordingSource,
    pub kind: String,
    pub summary_json: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HistoryEntry {
    pub id: String,
    pub cursor_ms: i64,
    pub local_day: String,
    pub source: RecordingSource,
    pub kind: String,
    pub summary: Result<HistorySummary, String>,
}

impl HistoryPageRow {
    pub fn into_entry(self) -> Result<HistoryEntry, String> {
        let cursor_ms = self
            .cursor_ms
            .parse::<i64>()
            .map_err(|_| "Invalid history cursor timestamp")?;
        if !(1..=MAX_TIMESTAMP_MS).contains(&cursor_ms) || !EventId(self.session_id.clone()).valid()
        {
            return Err("Invalid saved history cursor".into());
        }
        let summary = HistorySummary::decode(&self.summary_json).and_then(|summary| {
            if summary.completed_at.utc_ms != cursor_ms
                || summary.completed_at.local_date != self.local_day
                || summary.activity.kind() != self.kind
            {
                return Err("Saved summary does not match its history index".into());
            }
            Ok(summary)
        });
        Ok(HistoryEntry {
            id: self.session_id,
            cursor_ms,
            local_day: self.local_day,
            source: self.source,
            kind: self.kind,
            summary,
        })
    }
}

impl HistoryEntry {
    pub fn decode_detail(&self, row: HistoryRow) -> Result<Rc<LearningEvent>, String> {
        let event = LearningEvent::decode(&row.evidence).map_err(|error| error.to_string())?;
        let projection = HistorySummary::from_event(&event);
        if row.session_id != self.id
            || event.id.0 != self.id
            || event.completed_at.utc_ms != self.cursor_ms
            || event.completed_at.local_date != self.local_day
            || event.source != self.source
            || projection.activity.kind() != self.kind
        {
            return Err("Saved evidence does not match its history index".into());
        }
        match &self.summary {
            Ok(summary) if summary == &projection => Ok(Rc::new(event)),
            Ok(_) => Err("Saved evidence does not match its history summary".into()),
            Err(error) => Err(format!("Invalid saved history summary: {error}")),
        }
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct HistoryDayRow {
    pub day: String,
    pub practice: usize,
    pub games: usize,
    pub study_sets: usize,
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
    pub history: Vec<HistoryEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PageMetadata {
    pub index: usize,
    pub size: usize,
    pub visible: usize,
    pub has_next: bool,
}
