use zipeek_application::statistics::{ActivityBucket, RecognitionDistribution, Overview, LearningSummary};
use zipeek_services::learning::{LearningHistoryError, LearningHistoryRepository};
use zipeek_browser::time::{LearningClock, LearningTimeError};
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

pub async fn home_summary(repository: &LearningHistoryRepository) -> Result<LearningSummary, LearningSummaryError> {
        let now = Utc::now();
        let time = LearningClock::capture(now.timestamp_millis())?;
        let overview = repository
            .query_rows::<Overview>(LearningQuery::Overview {
                period: ReportingPeriod::default(),
            })
            .await?
            .into_iter()
            .next()
            .ok_or(LearningSummaryError::MissingOverview)?;
        let today = repository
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
            repository.query_rows(LearningQuery::Recognition {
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
