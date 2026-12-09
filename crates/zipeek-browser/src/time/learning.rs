use chrono::{DateTime, FixedOffset, Utc};
use js_sys::{Array, Date, Intl, Object, Reflect};
use thiserror::Error;
use wasm_bindgen::JsValue;
use zipeek_pedagogy::learning::{LearningTime, RecordingError};

#[derive(Debug, Error)]
pub enum LearningTimeError {
    #[error("Cannot determine learner timezone offset")]
    InvalidOffset,
    #[error("Cannot resolve learner timezone")]
    TimezoneResolution,
    #[error("Learner timezone is unavailable")]
    TimezoneUnavailable,
    #[error("Invalid learning timestamp")]
    InvalidTimestamp,
    #[error(transparent)]
    InvalidTime(#[from] RecordingError),
}

pub struct LearningClock;

impl LearningClock {
    pub fn capture(utc_ms: i64) -> Result<LearningTime, LearningTimeError> {
        let date = Date::new(&JsValue::from_f64(utc_ms as f64));
        let offset = -date.get_timezone_offset();
        if !offset.is_finite() || offset.fract() != 0.0 || offset.abs() >= 1440.0 {
            return Err(LearningTimeError::InvalidOffset);
        }
        let formatter = Intl::DateTimeFormat::new(&Array::new(), &Object::new());
        let timezone = Reflect::get(
            &formatter.resolved_options(),
            &JsValue::from_str("timeZone"),
        )
        .map_err(|_| LearningTimeError::TimezoneResolution)?
        .as_string()
        .ok_or(LearningTimeError::TimezoneUnavailable)?;
        let fixed =
            FixedOffset::east_opt(offset as i32 * 60).ok_or(LearningTimeError::InvalidOffset)?;
        let local_date = DateTime::<Utc>::from_timestamp_millis(utc_ms)
            .ok_or(LearningTimeError::InvalidTimestamp)?
            .with_timezone(&fixed)
            .format("%Y-%m-%d")
            .to_string();
        let time = LearningTime {
            utc_ms,
            timezone_iana: timezone,
            offset_minutes: offset as i32,
            local_date,
        };
        time.validate()?;
        Ok(time)
    }
}
