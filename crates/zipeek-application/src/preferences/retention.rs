use serde::{Deserialize, Serialize};

use super::PreferenceError;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HistoryRetentionAge {
    FiveMinutes,
    OneDay,
    #[default]
    SevenDays,
}

impl HistoryRetentionAge {
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::FiveMinutes, "5 minutes"),
        (Self::OneDay, "1 day"),
        (Self::SevenDays, "7 days"),
    ];

    pub const fn milliseconds(self) -> i64 {
        match self {
            Self::FiveMinutes => 300_000,
            Self::OneDay => 86_400_000,
            Self::SevenDays => 604_800_000,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HistoryRetention {
    pub enabled: bool,
    pub minimum_age: HistoryRetentionAge,
    pub interval_minutes: u16,
    pub batch_size: u16,
}

impl Default for HistoryRetention {
    fn default() -> Self {
        Self {
            enabled: false,
            minimum_age: HistoryRetentionAge::default(),
            interval_minutes: 5,
            batch_size: 5,
        }
    }
}

impl HistoryRetention {
    pub fn validate(self) -> Result<(), PreferenceError> {
        if !(1..=1440).contains(&self.interval_minutes) || !(1..=100).contains(&self.batch_size) {
            return Err(PreferenceError::InvalidHistoryRetention);
        }
        Ok(())
    }
}
