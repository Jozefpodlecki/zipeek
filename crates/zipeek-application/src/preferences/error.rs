use thiserror::Error;

#[derive(Debug, Error)]
pub enum PreferenceError {
    #[error(
        "History cleanup requires an interval of 1 to 1440 minutes and a batch of 1 to 100 events"
    )]
    InvalidHistoryRetention,
    #[error("Invalid speech voice preference")]
    InvalidVoice,
    #[error("Invalid recognition policy")]
    InvalidRecognitionPolicy,
    #[error("Matching mistake tolerance must be between 0 and 2")]
    InvalidMatchingMistakeTolerance,
    #[error("Generation retry count exceeds the supported range")]
    InvalidGenerationRetries,
    #[error("Automatic continuation delay must be between 0 and 2 seconds")]
    InvalidContinuationDelay,
    #[error("Illustration frequency must be between 0 and 100")]
    InvalidIllustrationFrequency,
    #[error("Too many preference changes")]
    TooManyChanges,
    #[error("Invalid preference path")]
    InvalidPath,
    #[error("Preference mutations must identify individual fields or complete atomic values")]
    InvalidMutationTarget,
    #[error("Invalid stored practice profile")]
    InvalidPracticeProfile,
    #[error("Unknown preference field")]
    UnknownField,
    #[error("Preference {} changed in another operation; refresh and retry", .0.join("."))]
    Conflict(Vec<String>),
    #[error("Invalid preference representation: {0}")]
    Representation(#[from] serde_json::Error),
}
