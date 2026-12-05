#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

pub mod writing;
pub mod curriculum;
pub mod grammar;
pub mod knowledge;

mod calendar;
mod clock;
mod journal;
mod recognition;

pub use calendar::{CalendarError, local_day_number};
pub use recognition::{
    AssessmentFormat, DailyStatus, DaySummary, EvidenceError, MistakeAllowance, RecognitionEvent,
    RecognitionIdentity, RecognitionProjection, RecognitionState, SessionEvidence,
    project_recognition,
};

pub use journal::{EvidenceJournal, JournalError, append_and_verify, project_committed};

pub use clock::{RecognitionClock, SystemRecognitionClock, project_at_clock};
pub mod learning;

pub mod worker_wire;
