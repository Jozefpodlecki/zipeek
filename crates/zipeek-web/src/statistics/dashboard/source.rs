use super::view::state::{DashboardState, DashboardTab, EvidenceView};
use chrono::{DateTime, Duration, Utc};
use serde::de::DeserializeOwned;
use std::rc::Rc;
use zipeek_application::statistics::{
    ActivityBucket, ActivityTimeline, HistoryDayRow, HistoryEntry, HistoryPageRow, ItemRow,
    Overview, PageMetadata, RecognitionBucket, RecognitionDistribution, RecognitionRow,
    SectionPayload,
};
use zipeek_db::contracts::HistoryRow;
use zipeek_db::learning::queries::{
    HistoryFilter, HistoryWeek, LearningQuery, PAGE_SIZE, ReportingPeriod,
};
use zipeek_pedagogy::learning::LearningEvent;
use zipeek_services::database::DatabaseService;
use zipeek_services::learning::LearningHistoryRepository;

#[derive(Clone)]
pub struct RecordedStatisticsSource(LearningHistoryRepository);

impl RecordedStatisticsSource {
    pub fn new(database: DatabaseService) -> Self {
        Self(LearningHistoryRepository::new(database))
    }

    async fn query<T: DeserializeOwned>(&self, query: LearningQuery) -> Result<Vec<T>, String> {
        self.0
            .query_rows(query)
            .await
            .map_err(|error| error.to_string())
    }

    async fn has_next<T: DeserializeOwned>(
        &self,
        count: usize,
        query: LearningQuery,
    ) -> Result<bool, String> {
        if count < PAGE_SIZE {
            return Ok(false);
        }
        Ok(!self.query::<T>(query).await?.is_empty())
    }

    pub async fn load_history_detail(
        &self,
        entry: &HistoryEntry,
    ) -> Result<Rc<LearningEvent>, String> {
        let rows = self
            .query::<HistoryRow>(LearningQuery::Event {
                id: entry.id.clone(),
            })
            .await?;
        if rows.len() != 1 {
            return Err("Saved activity no longer exists or has an invalid identity".into());
        }
        let row = rows.into_iter().next().ok_or("Missing saved activity")?;
        entry.decode_detail(row)
    }

    pub async fn load_calendar(
        &self,
        days: u16,
        mut filter: HistoryFilter,
        week: HistoryWeek,
    ) -> Result<Vec<HistoryDayRow>, String> {
        filter.day = None;
        self.query(LearningQuery::HistoryCalendar {
            period: reporting_period(days, Utc::now()),
            filter,
            week,
        })
        .await
    }

    pub async fn load(&self, request: &DashboardState) -> Result<SectionPayload, String> {
        let tab = request.tab;
        let now = Utc::now();
        let period = reporting_period(request.days, now);
        let offset = request.page * PAGE_SIZE;
        let overview = if tab == DashboardTab::History {
            Overview::default()
        } else {
            self.query::<Overview>(LearningQuery::Overview {
                period: period.clone(),
            })
            .await?
            .into_iter()
            .next()
            .ok_or("Missing statistics totals")?
        };
        let mut payload = SectionPayload {
            page: PageMetadata {
                index: request.page,
                size: request.page_size(),
                ..PageMetadata::default()
            },
            overview,
            ..SectionPayload::default()
        };
        match tab {
            DashboardTab::Overview | DashboardTab::Activity | DashboardTab::Insights => {
                let activity_rows = self
                    .query::<ActivityBucket>(LearningQuery::Activity {
                        period: period.clone(),
                    })
                    .await?;
                payload.activity =
                    ActivityTimeline::prepare(activity_rows).map_err(|error| error.to_string())?;
                payload.exercises = self
                    .query(LearningQuery::Exercises {
                        period: period.clone(),
                    })
                    .await?;
                payload.skills = self
                    .query(LearningQuery::Skills {
                        period: period.clone(),
                    })
                    .await?;
            }
            DashboardTab::Vocabulary
            | DashboardTab::Characters
            | DashboardTab::Grammar
            | DashboardTab::Review => {
                let domain = request.domain().map(str::to_owned);
                if request.view == EvidenceView::Recognition {
                    let domain = domain.ok_or("Choose a recognition subject")?;
                    payload.recognition_items = self
                        .query(LearningQuery::RecognitionItems {
                            as_of_ms: now.timestamp_millis(),
                            domain: domain.clone(),
                            offset,
                        })
                        .await?;
                    payload.page.visible = payload.recognition_items.len();
                    payload.page.has_next = self
                        .has_next::<RecognitionRow>(
                            payload.page.visible,
                            LearningQuery::RecognitionItems {
                                as_of_ms: now.timestamp_millis(),
                                domain,
                                offset: offset + PAGE_SIZE,
                            },
                        )
                        .await?;
                } else {
                    payload.items = self
                        .query(LearningQuery::Items {
                            period: period.clone(),
                            domain: domain.clone(),
                            offset,
                        })
                        .await?;
                    payload.page.visible = payload.items.len();
                    payload.page.has_next = self
                        .has_next::<ItemRow>(
                            payload.page.visible,
                            LearningQuery::Items {
                                period: period.clone(),
                                domain,
                                offset: offset + PAGE_SIZE,
                            },
                        )
                        .await?;
                }
                if tab == DashboardTab::Characters {
                    payload.sets = self
                        .query(LearningQuery::StudySets {
                            period: period.clone(),
                        })
                        .await?;
                }
            }
            DashboardTab::Skills => {
                payload.skills = self
                    .query(LearningQuery::Skills {
                        period: period.clone(),
                    })
                    .await?
            }
            DashboardTab::Games => {
                payload.games = self
                    .query(LearningQuery::Games {
                        period: period.clone(),
                    })
                    .await?
            }
            DashboardTab::History => {
                let rows = self
                    .query::<HistoryPageRow>(LearningQuery::History {
                        period: period.clone(),
                        before: request.cursor(),
                        at_or_before: request.history_anchor.clone(),
                        page_size: request.history_page_size,
                        filter: request.history_filter.clone(),
                    })
                    .await?;
                let limit = request.history_page_size.limit();
                payload.page.has_next = rows.len() > limit;
                payload.history = rows
                    .into_iter()
                    .take(limit)
                    .map(HistoryPageRow::into_entry)
                    .collect::<Result<_, _>>()?;
                payload.page.visible = payload.history.len();
            }
        }
        if matches!(
            tab,
            DashboardTab::Overview
                | DashboardTab::Vocabulary
                | DashboardTab::Characters
                | DashboardTab::Insights
        ) {
            let recognition_rows = self
                .query::<RecognitionBucket>(LearningQuery::Recognition {
                    as_of_ms: now.timestamp_millis(),
                })
                .await?;
            payload.recognition = RecognitionDistribution::prepare(recognition_rows)?;
        }
        Ok(payload)
    }
}

fn reporting_period(days: u16, now: DateTime<Utc>) -> ReportingPeriod {
    ReportingPeriod {
        start_ms: (days != 0).then(|| (now - Duration::days(i64::from(days))).timestamp_millis()),
        end_ms: None,
    }
}
