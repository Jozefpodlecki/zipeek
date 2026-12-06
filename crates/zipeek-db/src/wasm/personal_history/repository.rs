use js_sys::Array;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use wasm_bindgen::JsValue;
use zipeek_pedagogy::learning::{LearningEvent, analysis::ANALYSIS_BATCH_ITEMS};

use crate::PracticeOutcomeSummary;
use crate::learning::{
    analysis::{AnalysisCheckpoint, checkpoint_plan, source_revision_plan},
    projection::{affected_items, project_rows},
    queries::LearningQuery,
    recording_plan, schema,
};
use crate::word_sets::{self, READ_MEMBERS, READ_SETS, READ_STATE, ReplaceWordSets, UserWordSet};

use super::super::{
    DbError, duckdb_api::DbConnection, error::js_error, personal_storage::PersonalDatabase,
};
use super::{
    HistoryLock, HistoryRows, PersonalHistoryError, SnapshotError, snapshot::read_snapshot_bytes,
};

#[derive(Deserialize)]
struct StoredEvidence {
    evidence: String,
}

#[derive(Clone)]
pub struct PersonalLearningHistory {
    database: PersonalDatabase,
    lock: HistoryLock,
}

impl PersonalLearningHistory {
    pub fn new(database: PersonalDatabase) -> Self {
        Self {
            lock: HistoryLock::new(database.clone()),
            database,
        }
    }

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

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), DbError> {
        let plan = checkpoint_plan(&checkpoints).map_err(PersonalHistoryError::Validation)?;
        let items = checkpoints
            .iter()
            .map(|checkpoint| checkpoint.revision.item.clone())
            .collect::<Vec<_>>();
        let source = source_revision_plan(&items).map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let params = parameters(&source.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &source.sql,
                                &params,
                                "Verifying recognition source revisions",
                            )
                            .await?;
                        let params = parameters(&plan.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &plan.sql,
                                &params,
                                "Saving recognition analysis checkpoints",
                            )
                            .await?;
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing recognition analysis").await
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

    pub async fn word_sets(&self) -> Result<Option<Vec<UserWordSet>>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    read_word_sets(session.connection()).await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn replace_word_sets(&self, change: ReplaceWordSets) -> Result<(), DbError> {
        let statements = change
            .statements()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let current = read_word_sets(transaction.connection()).await?;
                        change
                            .check_current(&current)
                            .map_err(PersonalHistoryError::Validation)?;
                        for statement in statements {
                            let params = parameters(&statement.parameters)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    statement.sql,
                                    &params,
                                    "Writing Word Set records",
                                )
                                .await?;
                        }
                        if read_word_sets(transaction.connection()).await? != change.replacement {
                            return Err(PersonalHistoryError::WordSetReadBack("transaction").into());
                        }
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing Word Sets").await
                }
                .await;
                session.finish(result).await?;
                let reopened = database.connect().await?;
                let verified = async {
                    if read_word_sets(reopened.connection()).await? != change.replacement {
                        return Err(PersonalHistoryError::WordSetReadBack("commit").into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }

    pub async fn erase(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE).await
    }

    pub async fn erase_progress(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE_PROGRESS).await
    }

    async fn erase_statements(&self, statements: &'static str) -> Result<(), DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = transaction
                        .connection()
                        .query(statements)
                        .await
                        .map_err(|error| js_error("Erasing learning events", error))
                        .map(|_| ());
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing learning data").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn export_snapshot(&self) -> Result<Vec<u8>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    checkpoint(session.connection(), "Checkpointing learning database").await
                }
                .await;
                session.finish(result).await?;
                read_snapshot_bytes(database.storage().map_err(SnapshotError::from)?)
                    .await
                    .map_err(DbError::from)
            })
            .await
    }

    pub async fn import_simulation_batch(
        &self,
        rows: Vec<crate::contracts::HistoryRow>,
        mut progress: impl FnMut(usize, usize) + 'static,
    ) -> Result<(), DbError> {
        let batch = crate::learning::simulation::SimulationBatch::prepare(&rows)
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let total = batch.inserts.len() + 2 * batch.affected.len()
                            + batch.affected.len().div_ceil(ANALYSIS_BATCH_ITEMS);
                        let mut completed = 0;
                        progress(completed, total);
                        for (index, insert) in batch.inserts.into_iter().enumerate() {
                            let params = parameters(&insert.parameters)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    &insert.sql,
                                    &params,
                                    insert.operation,
                                )
                                .await
                                .map_err(|error| {
                                    log::error!("Simulator statement {} ({}; {} parameters) failed: {}", index + 1, insert.operation, insert.parameters.len(), error);
                                    error
                                })?;
                            completed += 1;
                            progress(completed, total);
                        }
                        let items = batch.affected.keys().cloned().collect::<Vec<_>>();
                        for (item, as_of) in batch.affected {
                            let params = parameters(&[
                                Value::String(item.domain().into()),
                                Value::String(item.key()),
                            ])?;
                            let raw = transaction
                                .connection()
                                .execute_prepared(
                                    schema::ITEM_RECOGNITION_EVIDENCE,
                                    &params,
                                    "Reading imported recognition evidence",
                                )
                                .await?;
                            completed += 1;
                            progress(completed, total);
                            let values = project_rows(&item, decode_rows(raw)?, as_of)
                                .map_err(PersonalHistoryError::Validation)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    schema::SAVE_RECOGNITION,
                                    &parameters(&values)?,
                                    "Saving imported recognition projection",
                                )
                                .await?;
                            completed += 1;
                            progress(completed, total);
                        }
                        for items in items.chunks(ANALYSIS_BATCH_ITEMS) {
                            let source = source_revision_plan(items)
                                .map_err(PersonalHistoryError::Validation)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    &source.sql,
                                    &parameters(&source.parameters)?,
                                    "Updating recognition source revision",
                                )
                                .await?;
                            completed += 1;
                            progress(completed, total);
                        }
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing simulation batch").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn commit(&self, id: &str, evidence: &str) -> Result<(), DbError> {
        let plan = recording_plan(id, evidence).map_err(PersonalHistoryError::Recording)?;
        let id = id.to_owned();
        let evidence = evidence.to_owned();
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        if let Some(saved) = read_event(transaction.connection(), &id).await? {
                            return if saved == evidence {
                                Ok(())
                            } else {
                                Err(PersonalHistoryError::ConflictingEvent(id.clone()).into())
                            };
                        }
                        for statement in plan {
                            let params = parameters(&statement.parameters)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    statement.sql,
                                    &params,
                                    "Recording learning evidence",
                                )
                                .await?;
                        }
                        let event = LearningEvent::decode(&evidence)
                            .map_err(PersonalHistoryError::Recording)?;
                        update_recognition(transaction.connection(), &event).await
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing learning event").await
                }
                .await;
                session.finish(result).await?;
                let reopened = database.connect().await?;
                let verified = async {
                    if read_event(reopened.connection(), &id).await?.as_deref()
                        != Some(evidence.as_str())
                    {
                        return Err(PersonalHistoryError::EventReadBack(id.clone()).into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }
}

fn parameters(values: &[Value]) -> Result<Array, DbError> {
    let result = Array::new();
    for value in values {
        let parameter = if value.is_null() {
            JsValue::NULL
        } else {
            serde_wasm_bindgen::to_value(value).map_err(PersonalHistoryError::Serialization)?
        };
        result.push(&parameter);
    }
    Ok(result)
}

fn decode_rows<T: DeserializeOwned>(rows: JsValue) -> Result<T, DbError> {
    serde_wasm_bindgen::from_value(rows)
        .map_err(|error| PersonalHistoryError::Serialization(error).into())
}

async fn initialize(connection: &DbConnection) -> Result<(), DbError> {
    connection
        .query(schema::INITIALIZE)
        .await
        .map_err(|error| js_error("Initializing learning schema", error))?;
    Ok(())
}

async fn checkpoint(connection: &DbConnection, operation: &'static str) -> Result<(), DbError> {
    connection
        .query("CHECKPOINT")
        .await
        .map_err(|error| js_error(operation, error))?;
    Ok(())
}

async fn read_event(connection: &DbConnection, id: &str) -> Result<Option<String>, DbError> {
    let params = parameters(&[Value::String(id.into())])?;
    let rows = connection
        .execute_prepared(schema::READ_EVENT, &params, "Reading learning event")
        .await?;
    let records: Vec<StoredEvidence> = decode_rows(rows)?;
    Ok(records.into_iter().next().map(|row| row.evidence))
}

async fn read_word_sets(connection: &DbConnection) -> Result<Option<Vec<UserWordSet>>, DbError> {
    async fn rows<T: DeserializeOwned>(
        connection: &DbConnection,
        sql: &str,
    ) -> Result<Vec<T>, DbError> {
        let raw = connection
            .execute_prepared(sql, &Array::new(), "Reading Word Set records")
            .await?;
        decode_rows(raw)
    }

    let state = rows(connection, READ_STATE).await?;
    let sets = rows(connection, READ_SETS).await?;
    let members = rows(connection, READ_MEMBERS).await?;
    word_sets::assemble(state, sets, members)
        .map_err(|error| PersonalHistoryError::Validation(error).into())
}

async fn update_recognition(
    connection: &DbConnection,
    event: &LearningEvent,
) -> Result<(), DbError> {
    let items = affected_items(event).into_iter().collect::<Vec<_>>();
    for item in &items {
        let params = parameters(&[
            Value::String(item.domain().into()),
            Value::String(item.key()),
        ])?;
        let raw = connection
            .execute_prepared(
                schema::ITEM_RECOGNITION_EVIDENCE,
                &params,
                "Reading recognition evidence",
            )
            .await?;
        let rows = decode_rows(raw)?;
        let values = project_rows(item, rows, event.completed_at.utc_ms)
            .map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&values)?;
        connection
            .execute_prepared(
                schema::SAVE_RECOGNITION,
                &params,
                "Saving recognition projection",
            )
            .await?;
    }
    for batch in items.chunks(ANALYSIS_BATCH_ITEMS) {
        let source = source_revision_plan(batch).map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&source.parameters)?;
        connection
            .execute_prepared(&source.sql, &params, "Updating recognition source revision")
            .await?;
    }
    Ok(())
}
