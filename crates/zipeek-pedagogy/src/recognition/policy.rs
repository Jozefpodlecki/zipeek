use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecognitionPolicy {
    pub required_days: u16,
    pub interval_hours: u16,
    pub daily_successes: u16,
    pub minimum_sessions: u16,
}

impl Default for RecognitionPolicy {
    fn default() -> Self {
        Self {
            required_days: 7,
            interval_hours: 24,
            daily_successes: 10,
            minimum_sessions: 3,
        }
    }
}

impl RecognitionPolicy {
    pub fn valid(self) -> bool {
        (1..=365).contains(&self.required_days)
            && self.interval_hours <= 24
            && (1..=1000).contains(&self.daily_successes)
            && (1..=1000).contains(&self.minimum_sessions)
    }

    pub fn interval_ms(self) -> i64 {
        i64::from(self.interval_hours) * 3_600_000
    }
}
