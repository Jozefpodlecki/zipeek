use chrono::{DateTime,FixedOffset,Utc};
use js_sys::{Array,Date,Intl,Object,Reflect};
use wasm_bindgen::JsValue;
use zipeek_pedagogy::learning::LearningTime;

pub fn capture(utc_ms: i64) -> Result<LearningTime,String> {
    let date = Date::new(&JsValue::from_f64(utc_ms as f64));
    let offset = -date.get_timezone_offset();
    if !offset.is_finite() || offset.fract() != 0.0 { return Err("Cannot determine learner timezone offset".into()); }
    let formatter = Intl::DateTimeFormat::new(&Array::new(), &Object::new());
    let timezone = Reflect::get(&formatter.resolved_options(),&JsValue::from_str("timeZone"))
        .map_err(|_| "Cannot resolve learner timezone")?.as_string().ok_or("Learner timezone is unavailable")?;
    let fixed = FixedOffset::east_opt(offset as i32 * 60).ok_or("Invalid learner offset")?;
    let local_date = DateTime::<Utc>::from_timestamp_millis(utc_ms).ok_or("Invalid learning timestamp")?
        .with_timezone(&fixed).format("%Y-%m-%d").to_string();
    let time = LearningTime { utc_ms, timezone_iana: timezone, offset_minutes: offset as i32,local_date };
    time.validate().map_err(|error| error.to_string())?;
    Ok(time)
}
