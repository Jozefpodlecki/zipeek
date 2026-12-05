use super::{activity::ActivityBucket, recognition::RecognitionDistribution, records::Overview};
use crate::statistics::{
    LearningClock, LearningHistoryError, LearningHistoryRepository, LearningTimeError,
};
use chrono::{Duration, Utc};
use thiserror::Error;
use zipeek_db::learning::queries::{LearningQuery, ReportingPeriod};

#[derive(Debug, Error)]
pub enum LearningSummaryError {
    #[error(transparent)]
    History(#[from] LearningHistoryError),
    #[error(transparent)]
    Time(#[from] LearningTimeError),
    #[error("Learning overview is missing")]
    MissingOverview,
    #[error("Invalid recognition summary: {0}")]
    Recognition(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct LearningSummary {
    pub overview: Overview,
    pub today: Option<ActivityBucket>,
    pub recognition: RecognitionDistribution,
}

impl LearningSummary {
    pub fn is_empty(&self) -> bool {
        self.overview.active_days == 0
            && self.overview.items == 0
            && self.recognition.vocabulary.total == 0
            && self.recognition.hanzi.total == 0
    }
}

impl LearningHistoryRepository {
    pub async fn home_summary(&self) -> Result<LearningSummary, LearningSummaryError> {
        let now = Utc::now();
        let time = LearningClock::capture(now.timestamp_millis())?;
        let overview = self
            .query_rows::<Overview>(LearningQuery::Overview {
                period: ReportingPeriod::default(),
            })
            .await?
            .into_iter()
            .next()
            .ok_or(LearningSummaryError::MissingOverview)?;
        let today = self
            .query_rows::<ActivityBucket>(LearningQuery::Activity {
                period: ReportingPeriod {
                    start_ms: Some((now - Duration::days(2)).timestamp_millis()),
                    end_ms: Some(now.timestamp_millis()),
                },
            })
            .await?
            .into_iter()
            .find(|row| row.day == time.local_date);
        let recognition = RecognitionDistribution::prepare(
            self.query_rows(LearningQuery::Recognition {
                as_of_ms: now.timestamp_millis(),
            })
            .await?,
        )
        .map_err(LearningSummaryError::Recognition)?;
        Ok(LearningSummary {
            overview,
            today,
            recognition,
        })
    }
}
