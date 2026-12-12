mod recognition;
pub(super) mod rehearsal;

pub use recognition::{
    RecognitionAttemptSimulator, RecognitionOutcome, RecognitionScheduler,
    WeightedRecognitionAttempts,
};

pub(super) const QUALIFYING_SESSIONS: usize = 10;
