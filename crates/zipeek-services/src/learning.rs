use crate::{ServiceError, database::DatabaseService};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use std::collections::BTreeMap;
use thiserror::Error;
use zipeek_db::learning::analysis::AnalysisCheckpoint;
use zipeek_db::{
    EvidenceError, PracticeOutcomeSummary, contracts::HistoryRow, learning::queries::LearningQuery,
};
use zipeek_pedagogy::learning::assessment::{AssessmentCapability, AssessmentEvidence};
use zipeek_pedagogy::learning::*;

#[derive(Debug, Error)]
pub enum LearningHistoryError {
    #[error(transparent)]
    Database(#[from] ServiceError),
    #[error(transparent)]
    Recording(#[from] RecordingError),
    #[error(transparent)]
    Decode(#[from] serde_json::Error),
    #[error(transparent)]
    Evidence(#[from] EvidenceError),
    #[error("Invalid learning query: {0}")]
    Query(String),
    #[error("Mismatched learning event identity")]
    IdentityMismatch,
    #[error("Empty evidence page")]
    EmptyPage,
    #[error("Invalid saved session count")]
    InvalidCount,
}

#[derive(Deserialize)]
struct RecordedRound {
    event_id: String,
    evidence: String,
}

#[derive(Deserialize)]
struct RecordedEvidence {
    evidence: String,
}

#[derive(Clone)]
pub struct LearningHistoryRepository(DatabaseService);

impl LearningHistoryRepository {
    pub fn new(database: DatabaseService) -> Self {
        Self(database)
    }

    pub async fn commit(&self, id: &str, evidence: &str) -> Result<(), LearningHistoryError> {
        let event = LearningEvent::decode(evidence)?;
        if event.id.0 != id {
            return Err(LearningHistoryError::IdentityMismatch);
        }
        self.0.commit_history(id, evidence).await?;
        Ok(())
    }

    pub async fn query(&self, query: LearningQuery) -> Result<Vec<Value>, LearningHistoryError> {
        query.plan().map_err(LearningHistoryError::Query)?;
        Ok(self.0.learning_query(query).await?)
    }

    pub async fn query_rows<T: DeserializeOwned>(
        &self,
        query: LearningQuery,
    ) -> Result<Vec<T>, LearningHistoryError> {
        self.query(query)
            .await?
            .into_iter()
            .map(|row| serde_json::from_value(row).map_err(LearningHistoryError::from))
            .collect()
    }

    pub async fn material_assessments(
        &self,
        items: &[LearningItem],
        capability: AssessmentCapability,
    ) -> Result<Vec<(String, AssessmentEvidence)>, LearningHistoryError> {
        #[derive(Deserialize)]
        struct Row {
            observation_id: String,
            details_json: String,
        }
        let mut result = Vec::new();
        for chunk in items.chunks(128) {
            let rows: Vec<Row> = self
                .query_rows(LearningQuery::MaterialAssessments {
                    items: chunk.to_vec(),
                    capability: capability_key(capability).to_owned(),
                })
                .await?;
            for row in rows {
                let evidence: AssessmentEvidence = serde_json::from_str(&row.details_json)?;
                if !evidence.valid()
                    || evidence.capability != capability
                    || !evidence
                        .item
                        .as_ref()
                        .is_some_and(|item| chunk.contains(item))
                {
                    return Err(LearningHistoryError::Query(
                        "Invalid material assessment evidence".into(),
                    ));
                }
                result.push((row.observation_id, evidence));
            }
        }
        Ok(result)
    }

    pub async fn practice_round_evidence(
        &self,
        session_id: &str,
        event_ids: Vec<String>,
    ) -> Result<BTreeMap<String, String>, LearningHistoryError> {
        Ok(self
            .query_rows::<RecordedRound>(LearningQuery::PracticeRoundEvents {
                session_id: session_id.to_owned(),
                event_ids,
            })
            .await?
            .into_iter()
            .map(|row| (row.event_id, row.evidence))
            .collect())
    }

    pub async fn event_evidence(&self, id: &str) -> Result<Vec<String>, LearningHistoryError> {
        Ok(self
            .query_rows::<RecordedEvidence>(LearningQuery::Event { id: id.to_owned() })
            .await?
            .into_iter()
            .map(|row| row.evidence)
            .collect())
    }

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), LearningHistoryError> {
        Ok(self.0.save_analysis_checkpoints(checkpoints).await?)
    }

    pub async fn erase_progress(&self) -> Result<(), LearningHistoryError> {
        self.0.erase_learning_progress().await?;
        Ok(())
    }

    pub async fn recorded_rows(&self) -> Result<Vec<HistoryRow>, LearningHistoryError> {
        let mut result = Vec::new();
        let mut before = None;
        loop {
            let page = self
                .query_rows::<HistoryRow>(LearningQuery::Evidence {
                    before: before.clone(),
                })
                .await?;
            if page.is_empty() {
                break;
            }
            let last = page.last().ok_or(LearningHistoryError::EmptyPage)?;
            let event = LearningEvent::decode(&last.evidence)?;
            before = Some((event.completed_at.utc_ms, event.id.0));
            result.extend(page);
        }
        Ok(result)
    }

    pub async fn summary(&self) -> Result<PracticeOutcomeSummary, LearningHistoryError> {
        let rows = self.recorded_rows().await?;
        Ok(PracticeOutcomeSummary::from_evidence_rows(
            rows.iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )?)
    }

    pub async fn count(&self) -> Result<u64, LearningHistoryError> {
        let rows = self
            .query(LearningQuery::Overview {
                period: Default::default(),
            })
            .await?;
        rows.first()
            .and_then(|row| row["sessions"].as_u64())
            .ok_or(LearningHistoryError::InvalidCount)
    }

    pub async fn erase(&self) -> Result<(), LearningHistoryError> {
        self.0.erase_history().await?;
        Ok(())
    }
}

impl LearningHistoryRepository {
    pub async fn mistake_vocabulary_page(
        &self,
        newest_first: bool,
        exercise: Option<String>,
        start_ms: i64,
        end_ms: i64,
        after: Option<(i64, String)>,
    ) -> Result<Vec<MistakeVocabularyRow>, LearningHistoryError> {
        self.query_rows(LearningQuery::MistakeVocabulary {
            newest_first,
            exercise,
            start_ms,
            end_ms,
            after,
        })
        .await
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct MistakeVocabularyRow {
    pub word_id: String,
    pub last_mistake_ms: String,
}
