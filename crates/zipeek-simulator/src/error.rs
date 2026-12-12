use thiserror::Error;
use zipeek_pedagogy::knowledge::KnowledgeError;

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ScenarioConfigError {
    #[error("At least one practice exercise must have a nonzero weight")]
    NoPracticeActivities,
    #[error("No enabled exercise can simulate {subject} practice")]
    NoExercisesForSubject { subject: &'static str },
    #[error("Recognition exercises cannot both be disabled when recognition is requested")]
    RecognitionDisabled,
    #[error("History months {months} must be between 1 and 6")]
    InvalidMonths { months: u8 },
    #[error(
        "Session spacing must be 2–6 hours, Practice duration 0–60 minutes and revision intervals ordered within 1–14 days"
    )]
    InvalidTiming,
    #[error("Recognition stages total {total}%, expected 100%")]
    InvalidStageTotal { total: u16 },
    #[error("{subject} target {requested} exceeds the maximum {maximum}")]
    TargetTooLarge {
        subject: &'static str,
        requested: usize,
        maximum: usize,
    },
    #[error("Simulation event estimate exceeds its supported size")]
    EventLimitExceeded,
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum ScenarioBuildError {
    #[error(transparent)]
    Configuration(#[from] ScenarioConfigError),
    #[error("Simulation generation was stopped")]
    Cancelled,
    #[error("No available exercise can simulate {subject} practice")]
    NoAvailableExercise { subject: &'static str },
    #[error("Simulation generation is not complete")]
    Incomplete,
    #[error("Invalid simulation start date")]
    InvalidStartDate,
    #[error("Simulated activity extends past the requested end time")]
    OutsideTimeline,
    #[error("An observation falls outside the scenario timeline")]
    ObservationOutOfRange,
    #[error("Simulated assessment refers to an item outside its configured target range")]
    InvalidItemIndex,
    #[error("Generated game result is invalid")]
    InvalidGameResult,
    #[error("Invalid recognition credit")]
    InvalidRecognition,
    #[error("Recognition credits violate the per-session/day contract")]
    InvalidRecognitionDistribution,
    #[error("Recognition stage allocation does not contain item {index}")]
    InvalidStageAllocation { index: usize },
    #[error("Generated recognition streak is invalid")]
    InvalidRecognitionStreak,
    #[error("A qualifying day has no final assessment session")]
    MissingAssessment,
    #[error("Recognition days are less than 24 hours apart")]
    RecognitionTooSoon,
    #[error("Generated recognition stage totals do not match configuration")]
    StageMismatch,
    #[error("Invalid synthetic rehearsal context or recognition credit")]
    InvalidSyntheticRehearsal,
    #[error("Synthetic knowledge projection failed: {0:?}")]
    KnowledgeProjection(KnowledgeError),
    #[error("Generated observed-item totals do not match configuration")]
    ObservedItemMismatch,
}
