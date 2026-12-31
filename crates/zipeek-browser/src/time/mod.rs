#[cfg(feature = "time")]
mod performance;
#[cfg(feature = "time")]
pub use performance::{PerformanceClock, yield_to_browser};

#[cfg(feature = "learning-clock")]
mod learning;
#[cfg(feature = "learning-clock")]
pub use learning::{LearningClock, LearningTimeError};

#[cfg(feature = "time")]
pub fn utc_now_ms() -> Option<i64> {
    let value = js_sys::Date::now();
    (value.is_finite() && (1.0..=8_640_000_000_000_000.0).contains(&value)).then_some(value as i64)
}
