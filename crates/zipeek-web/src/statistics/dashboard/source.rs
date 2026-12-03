use super::view::state::{DashboardState, DashboardTab, EvidenceView};
pub use super::records::*;
use crate::statistics::learning_history;
use chrono::{Duration, Utc};
use serde::de::DeserializeOwned;
use web_sys::Document;
use zipeek_db::{
    contracts::HistoryRow,
    learning::queries::{LearningQuery, PAGE_SIZE, ReportingPeriod},
};
use zipeek_pedagogy::learning::{LearningEvent, LearningEventKind};
use zipeek_services::database::DatabaseService;

#[derive(Clone)]
pub struct RecordedStatisticsSource {
    pub database: DatabaseService,
    pub document: Document,
}

impl RecordedStatisticsSource {
    async fn query<T: DeserializeOwned>(&self, query: LearningQuery) -> Result<Vec<T>, String> {
        learning_history::query(&self.database, &self.document, query)
            .await?
            .into_iter()
            .map(|row| {
                serde_json::from_value(row)
                    .map_err(|error| format!("Invalid statistics response: {error}"))
            })
            .collect()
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

    pub async fn load(&self, request: &DashboardState) -> Result<SectionPayload, String> {
        let tab = request.tab;
        let now = Utc::now();
        let period = ReportingPeriod {
            start_ms: (request.days != 0)
                .then(|| (now - Duration::days(i64::from(request.days))).timestamp_millis()),
            end_ms: None,
        };
        let offset = request.page * PAGE_SIZE;
        let overview = self
            .query::<Overview>(LearningQuery::Overview {
                period: period.clone(),
            })
            .await?
            .into_iter()
            .next()
            .ok_or("Missing statistics totals")?;
        let mut payload = SectionPayload {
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
                    .query::<HistoryRow>(LearningQuery::History {
                        period: period.clone(),
                        before: request.cursor(),
                    })
                    .await?;
                payload.history = rows
                    .into_iter()
                    .map(|row| {
                        LearningEvent::decode(&row.evidence).map_err(|error| error.to_string())
                    })
                    .collect::<Result<_, _>>()?;
                payload.page.visible = payload.history.len();
                let before = payload
                    .history
                    .last()
                    .map(|event| (event.completed_at.utc_ms, event.id.0.clone()));
                payload.page.has_next = self
                    .has_next::<HistoryRow>(
                        payload.page.visible,
                        LearningQuery::History {
                            period: period.clone(),
                            before,
                        },
                    )
                    .await?;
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

pub fn activity_title(event: &LearningEvent) -> String {
    match &event.activity {
        LearningEventKind::Practice { attempts } => {
            format!("Practice: {} attempts", attempts.len())
        }
        LearningEventKind::Game(result) => format!(
            "{}: {} of {} rounds correct",
            result.game().title(),
            result.correct_rounds(),
            result.round_count()
        ),
        LearningEventKind::StudySet(set) => {
            format!("Acquired {}: {} items", set.title, set.items.len())
        }
    }
}
