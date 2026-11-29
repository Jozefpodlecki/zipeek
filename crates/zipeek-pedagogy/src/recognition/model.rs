use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AssessmentFormat {
    IndependentRecall,
    ValidatedChoice { validation_id: String },
    SupportingOnly,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEvidence {
    pub session_id: String,
    pub completed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognitionEvent {
    pub attempt_id: String,
    pub character: char,
    pub session: SessionEvidence,
    pub occurred_at_utc_ms: i64,
    pub timezone_iana: String,
    pub timezone_offset_minutes: i32,
    pub local_date: String,
    pub mistake_allowance: MistakeAllowance,
    pub evaluator_id: String,
    pub assessment_version: String,
    pub correct: bool,
    pub assisted: bool,
    pub format: AssessmentFormat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DailyStatus {
    InProgress,
    Qualified,
    Failed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognitionState {
    pub character: char,
    pub streak_days: usize,
    pub acquired_at_utc_ms: Option<i64>,
    pub needs_review: bool,
    pub current_day: Option<String>,
    pub current_day_status: Option<DailyStatus>,
    pub current_day_correct: usize,
    pub current_day_mistakes: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DaySummary {
    pub character: char,
    pub local_date: String,
    pub valid_correct: usize,
    pub mistakes: usize,
    pub credited_sessions: usize,
    pub status: DailyStatus,
    pub qualified_at_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecognitionProjection {
    pub days: Vec<DaySummary>,
    pub states: BTreeMap<char, RecognitionState>,
    pub accepted_attempts: usize,
    pub supporting_attempts: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EvidenceError {
    InvalidAttempt,
    InvalidCalendar,
    InvalidTime,
    ConflictingDuplicate(String),
    FutureEvidence,
    InconsistentDayPolicy,
}

