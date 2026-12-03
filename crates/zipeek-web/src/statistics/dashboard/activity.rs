use chrono::{Datelike, Duration, NaiveDate};
use serde::Deserialize;
use std::{collections::BTreeMap, rc::Rc};
use thiserror::Error;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActivityGrouping {
    #[default]
    Daily,
    Weekly,
    Monthly,
}

impl ActivityGrouping {
    pub const ALL: [Self; 3] = [Self::Daily, Self::Weekly, Self::Monthly];
    pub const fn label(self) -> &'static str {
        match self {
            Self::Daily => "Daily",
            Self::Weekly => "Weekly",
            Self::Monthly => "Monthly",
        }
    }
    fn interval_start(self, date: NaiveDate) -> Result<NaiveDate, ActivityProjectionError> {
        match self {
            Self::Daily => Ok(date),
            Self::Weekly => date
                .checked_sub_signed(Duration::days(i64::from(
                    date.weekday().num_days_from_monday(),
                )))
                .ok_or(ActivityProjectionError::DateRange),
            Self::Monthly => date.with_day(1).ok_or(ActivityProjectionError::DateRange),
        }
    }
    fn interval_label(self, date: NaiveDate) -> String {
        match self {
            Self::Daily => date.format("%Y-%m-%d").to_string(),
            Self::Weekly => format!("{}-W{:02}", date.iso_week().year(), date.iso_week().week()),
            Self::Monthly => date.format("%Y-%m").to_string(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct ActivityBucket {
    pub day: String,
    pub events: usize,
    pub sessions: usize,
    pub games: usize,
    pub attempts: usize,
    pub assessed: usize,
    pub correct: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActivityTotals {
    pub practice_sessions: usize,
    pub game_sessions: usize,
    pub assessed_attempts: usize,
    pub correct_attempts: usize,
}

impl ActivityTotals {
    fn accumulate(&mut self, row: &ActivityBucket) -> Result<(), ActivityProjectionError> {
        self.practice_sessions = self
            .practice_sessions
            .checked_add(row.sessions)
            .ok_or(ActivityProjectionError::CountOverflow)?;
        self.game_sessions = self
            .game_sessions
            .checked_add(row.games)
            .ok_or(ActivityProjectionError::CountOverflow)?;
        self.assessed_attempts = self
            .assessed_attempts
            .checked_add(row.assessed)
            .ok_or(ActivityProjectionError::CountOverflow)?;
        self.correct_attempts = self
            .correct_attempts
            .checked_add(row.correct)
            .ok_or(ActivityProjectionError::CountOverflow)?;
        Ok(())
    }
    fn sessions(self) -> Result<usize, ActivityProjectionError> {
        self.practice_sessions
            .checked_add(self.game_sessions)
            .ok_or(ActivityProjectionError::CountOverflow)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActivityPoint {
    pub label: String,
    pub totals: ActivityTotals,
    pub sessions: usize,
    pub bar_height_percent: u8,
    pub practice_share_percent: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActivitySeries {
    pub points: Rc<[ActivityPoint]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActivityTimeline {
    pub daily: ActivitySeries,
    pub weekly: ActivitySeries,
    pub monthly: ActivitySeries,
}

#[derive(Clone, Debug, PartialEq, Eq, Error)]
pub enum ActivityProjectionError {
    #[error("Invalid recorded activity date: {0}")]
    InvalidDate(String),
    #[error("Activity interval exceeds the supported calendar range")]
    DateRange,
    #[error("Recorded activity counts exceed the supported range")]
    CountOverflow,
    #[error("Correct activity outcomes exceed assessed attempts on {0}")]
    InvalidCounts(String),
}

impl ActivityTimeline {
    pub fn prepare(rows: Vec<ActivityBucket>) -> Result<Self, ActivityProjectionError> {
        let dated = rows
            .into_iter()
            .map(|row| {
                if row.correct > row.assessed {
                    return Err(ActivityProjectionError::InvalidCounts(row.day));
                }
                let date = NaiveDate::parse_from_str(&row.day, "%Y-%m-%d")
                    .map_err(|_| ActivityProjectionError::InvalidDate(row.day.clone()))?;
                Ok((date, row))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            daily: ActivitySeries::prepare(&dated, ActivityGrouping::Daily)?,
            weekly: ActivitySeries::prepare(&dated, ActivityGrouping::Weekly)?,
            monthly: ActivitySeries::prepare(&dated, ActivityGrouping::Monthly)?,
        })
    }
    pub const fn series(&self, grouping: ActivityGrouping) -> &ActivitySeries {
        match grouping {
            ActivityGrouping::Daily => &self.daily,
            ActivityGrouping::Weekly => &self.weekly,
            ActivityGrouping::Monthly => &self.monthly,
        }
    }
}

impl ActivitySeries {
    fn prepare(
        rows: &[(NaiveDate, ActivityBucket)],
        grouping: ActivityGrouping,
    ) -> Result<Self, ActivityProjectionError> {
        let mut intervals = BTreeMap::<NaiveDate, ActivityTotals>::new();
        for (date, row) in rows {
            intervals
                .entry(grouping.interval_start(*date)?)
                .or_default()
                .accumulate(row)?;
        }
        let maximum = intervals
            .values()
            .map(|totals| totals.sessions())
            .collect::<Result<Vec<_>, _>>()?
            .into_iter()
            .max()
            .unwrap_or(1)
            .max(1);
        let points = intervals
            .into_iter()
            .map(|(date, totals)| {
                let sessions = totals.sessions()?;
                Ok(ActivityPoint {
                    label: grouping.interval_label(date),
                    totals,
                    sessions,
                    bar_height_percent: ((sessions as u128 * 100) / maximum as u128) as u8,
                    practice_share_percent: (totals.practice_sessions as u128 * 100)
                        .checked_div(sessions as u128)
                        .unwrap_or_default() as u8,
                })
            })
            .collect::<Result<Vec<_>, ActivityProjectionError>>()?;
        Ok(Self {
            points: points.into(),
        })
    }
}

