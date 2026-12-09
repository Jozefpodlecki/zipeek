#[cfg(feature = "time")]
mod performance;
#[cfg(feature = "time")]
pub use performance::{PerformanceClock, yield_to_browser};

#[cfg(feature = "learning-clock")]
mod learning;
#[cfg(feature = "learning-clock")]
pub use learning::{LearningClock, LearningTimeError};
