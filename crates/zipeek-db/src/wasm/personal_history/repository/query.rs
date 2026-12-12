use super::super::{HistoryRows, PersonalHistoryError};
use super::PersonalLearningHistory;
use super::connection::{decode_rows, initialize, parameters};
use crate::wasm::{DbError, duckdb_api::DbConnection};
use crate::{
    PracticeOutcomeSummary,
    learning::{queries::LearningQuery, schema},
};
use serde::Deserialize;
use serde_json::Value;

#[derive(Deserialize)]
struct StoredEvidence {
    evidence: String,
}

impl PersonalLearningHistory {
    pub async fn query(&self, query: LearningQuery) -> Result<Vec<Value>, DbError> {
        let plan = query.plan().map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let params = parameters(&plan.parameters)?;
                    let rows = session
                        .connection()
                        .execute_prepared(&plan.sql, &params, "Querying learning data")
                        .await?;
                    decode_rows(rows)
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn recorded_rows(&self) -> Result<HistoryRows, DbError> {
        let values = self.query(LearningQuery::Evidence { before: None }).await?;
        let rows = values
            .into_iter()
            .map(|value| serde_json::from_value(value).map_err(PersonalHistoryError::Json))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(HistoryRows::new(rows))
    }

    pub async fn recorded_session_count(&self) -> Result<u64, DbError> {
        let rows = self
            .query(LearningQuery::Overview {
                period: Default::default(),
            })
            .await?;
        rows.first()
            .and_then(|row| row["sessions"].as_u64())
            .ok_or_else(|| PersonalHistoryError::InvalidSessionCount.into())
    }

    pub async fn recorded_outcome_summary(&self) -> Result<PracticeOutcomeSummary, DbError> {
        let rows = self.recorded_rows().await?;
        PracticeOutcomeSummary::from_evidence_rows(
            rows.as_slice()
                .iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )
        .map_err(DbError::from)
    }
}

pub(super) async fn read_event(
    connection: &DbConnection,
    id: &str,
) -> Result<Option<String>, DbError> {
    let params = parameters(&[Value::String(id.into())])?;
    let rows = connection
        .execute_prepared(schema::READ_EVENT, &params, "Reading learning event")
        .await?;
    let records: Vec<StoredEvidence> = decode_rows(rows)?;
    Ok(records.into_iter().next().map(|row| row.evidence))
}
