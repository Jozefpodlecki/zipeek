mod evidence;
mod model;
mod policy;
mod projection;

pub use policy::RecognitionPolicy;

pub use model::{
    AssessmentFormat, DailyStatus, DaySummary, EvidenceError, MistakeAllowance, RecognitionEvent,
    RecognitionIdentity, RecognitionProjection, RecognitionState, SessionEvidence,
};
pub use projection::project_recognition;

#[cfg(test)]
mod tests;
