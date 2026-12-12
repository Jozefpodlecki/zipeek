use crate::learning::LearningItem;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MistakeAllowance {
    Strict,
    One,
    Two,
}

impl MistakeAllowance {
    pub const fn maximum(self) -> usize {
        match self {
            Self::Strict => 0,
            Self::One => 1,
            Self::Two => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssessmentFormat {
    IndependentRecall,
    ValidatedChoice { validation_id: String },
    SupportingOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEvidence {
    pub session_id: String,
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecognitionEvent<I = char> {
    pub attempt_id: String,
    pub character: I,
    pub session: SessionEvidence,
    pub occurred_at_utc_ms: i64,
    pub timezone_iana: String,
    pub timezone_offset_minutes: i32,
    pub local_date: String,
    pub mistake_allowance: MistakeAllowance,
    pub policy: super::RecognitionPolicy,
    pub evaluator_id: String,
    pub assessment_version: String,
    pub correct: bool,
    pub assisted: bool,
    pub format: AssessmentFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DailyStatus {
    InProgress,
    Qualified,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecognitionState<I = char> {
    pub character: I,
    pub streak_days: usize,
    pub acquired_at_utc_ms: Option<i64>,
    pub needs_review: bool,
    pub current_day: Option<String>,
    pub current_day_status: Option<DailyStatus>,
    pub current_day_correct: usize,
    pub current_day_mistakes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySummary<I = char> {
    pub character: I,
    pub local_date: String,
    pub valid_correct: usize,
    pub mistakes: usize,
    pub credited_sessions: usize,
    pub status: DailyStatus,
    pub qualified_at_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognitionProjection<I: Ord = char> {
    pub days: Vec<DaySummary<I>>,
    pub states: BTreeMap<I, RecognitionState<I>>,
    pub accepted_attempts: usize,
    pub supporting_attempts: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EvidenceError {
    InvalidAttempt,
    InvalidCalendar,
    InvalidTime,
    ConflictingDuplicate(String),
    FutureEvidence,
    InconsistentDayPolicy,
}

pub trait RecognitionIdentity: Clone + Ord {
    fn valid_identity(&self) -> bool;
}
impl RecognitionIdentity for char {
    fn valid_identity(&self) -> bool {
        matches!(*self as u32, 0x3400..=0x9fff | 0x20000..=0x323af)
    }
}
impl RecognitionIdentity for LearningItem {
    fn valid_identity(&self) -> bool {
        self.valid() && matches!(self, Self::Hanzi(_) | Self::Vocabulary(_))
    }
}
