use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SessionStateError {
    #[error("Invalid Practice session ID")]
    InvalidId,
    #[error("Invalid Practice schedule: {0}")]
    InvalidSchedule(String),
    #[error("Invalid stored Practice session")]
    InvalidStoredSession,
    #[error("An unfinished Practice session already exists")]
    ExistingSession,
    #[error("Operation targets the wrong Practice session")]
    WrongSession,
    #[error("Practice session changed; reload before retrying")]
    OutOfDate,
    #[error("Practice exercise is not ready")]
    NotReady,
    #[error("Practice session has already finished")]
    AlreadyFinished,
    #[error("Invalid Practice exercise result")]
    InvalidResult,
    #[error("Stale Practice generation response")]
    StaleGeneration,
    #[error("Practice session storage failed: {0}")]
    EvidenceEncoding(String),
}
