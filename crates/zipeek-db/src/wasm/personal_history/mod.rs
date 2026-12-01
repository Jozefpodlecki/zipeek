use js_sys::Array;
use serde::Deserialize;
use serde_json::Value;
use web_sys::Document;

use super::duckdb_api::DbConnection;
use super::error::js_error;
use super::personal_storage::{PersonalDatabase, finish_session};
use super::prepared::execute_prepared;
use super::rows::table_rows;
use super::DbError;
use crate::contracts::HistoryRow;
use crate::learning::{recording_plan, schema, queries::LearningQuery};

mod history_lock;
pub(super) use history_lock::HistoryLock;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryRows(Vec<HistoryRow>);
impl HistoryRows {
    pub fn as_slice(&self) -> &[HistoryRow] { &self.0 }
    pub fn into_vec(self) -> Vec<HistoryRow> { self.0 }
}
impl IntoIterator for HistoryRows {
    type Item = HistoryRow;
    type IntoIter = std::vec::IntoIter<HistoryRow>;
    fn into_iter(self) -> Self::IntoIter { self.0.into_iter() }
}

#[derive(Deserialize)]
struct StoredEvidence { evidence: String }

#[derive(Clone)]
pub struct PersonalLearningHistory { document: Document, lock: HistoryLock }

impl PersonalLearningHistory {
    pub fn new(document: Document) -> Self {
        Self { lock: HistoryLock::new(document.clone()), document }
    }

    pub async fn query(&self, query: LearningQuery) -> Result<Vec<Value>, DbError> {
        let plan = query.plan().map_err(DbError::Decode)?;
        let document = self.document.clone();
        self.lock.run("Querying learning data", move || async move {
            let (_, session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                let params = parameters(&plan.parameters)?;
                let rows = execute_prepared(&session.connection, &plan.sql, &params, "Querying learning data").await?;
                serde_wasm_bindgen::from_value(rows).map_err(|error| DbError::Decode(error.to_string()))
            }.await;
            finish_session(session, result).await
        }).await
    }

    pub async fn recorded_rows(&self) -> Result<HistoryRows, DbError> {
        let values = self.query(LearningQuery::Evidence { before: None }).await?;
        let rows = values.into_iter().map(|value| serde_json::from_value(value).map_err(|error| DbError::Decode(error.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(HistoryRows(rows))
    }

    pub async fn recorded_session_count(&self) -> Result<u64, DbError> {
        let rows = self.query(LearningQuery::Overview { period: Default::default() }).await?;
        rows.first().and_then(|row| row["sessions"].as_u64()).ok_or_else(|| DbError::Decode("Invalid session count".into()))
    }

    pub async fn recorded_outcome_summary(&self) -> Result<crate::PracticeOutcomeSummary, DbError> {
        let rows = self.recorded_rows().await?;
        crate::PracticeOutcomeSummary::from_evidence_rows(rows.as_slice().iter().map(|row| (row.session_id.as_str(),row.evidence.as_str()))).map_err(DbError::from)
    }

    pub async fn erase(&self) -> Result<(), DbError> {
        let document = self.document.clone();
        self.lock.run("Erasing learning data", move || async move {
            let (_, mut session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                let mut transaction = session.connection.begin_transaction().await?;
                let operation = transaction.connection().query(schema::ERASE).await
                    .map_err(|error| js_error("Erasing learning events", error))
                    .map(|_| ());
                transaction.complete(operation).await?;
                session.connection.query("CHECKPOINT").await.map_err(|error| js_error("Checkpointing learning data",error))?;
                Ok(())
            }.await;
            finish_session(session,result).await
        }).await
    }

    pub async fn commit(&self, id: &str, evidence: &str) -> Result<(), DbError> {
        let plan = recording_plan(id,evidence).map_err(|error| DbError::Decode(error.to_string()))?;
        let id = id.to_owned();
        let evidence = evidence.to_owned();
        let document = self.document.clone();
        self.lock.run("Recording learning event", move || async move {
            let (database,mut session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                let mut transaction = session.connection.begin_transaction().await?;
                let operation = async {
                    let existing = read_event(transaction.connection(), &id).await?;
                    if let Some(saved) = existing {
                        return if saved == evidence { Ok(()) } else { Err(DbError::Decode(format!("Conflicting event {id}"))) };
                    }
                    for statement in plan {
                        execute_prepared(transaction.connection(),statement.sql,&parameters(&statement.parameters)?,"Recording learning evidence").await?;
                    }
                    let event = zipeek_pedagogy::learning::LearningEvent::decode(&evidence).map_err(|error|DbError::Decode(error.to_string()))?;
                    for item in crate::learning::projection::affected_items(&event) {
                        let raw = execute_prepared(transaction.connection(),schema::ITEM_RECOGNITION_EVIDENCE,&parameters(&[Value::String(item.domain().into()),Value::String(item.key())])?,"Reading recognition evidence").await?;
                        let rows = serde_wasm_bindgen::from_value(raw).map_err(|error|DbError::Decode(error.to_string()))?;
                        let values = crate::learning::projection::project_rows(&item,rows,event.completed_at.utc_ms).map_err(DbError::Decode)?;
                        execute_prepared(transaction.connection(),schema::SAVE_RECOGNITION,&parameters(&values)?,"Saving recognition projection").await?;
                    }
                    Ok(())
                }.await;
                transaction.complete(operation).await?;
                session.connection.query("CHECKPOINT").await.map_err(|error| js_error("Checkpointing learning event",error))?;
                Ok(())
            }.await;
            finish_session(session,result).await?;
            let reopened = database.connect().await?;
            let verified = async {
                if read_event(&reopened.connection,&id).await?.as_deref() != Some(evidence.as_str()) {
                    return Err(DbError::Decode(format!("Read-back failed for event {id}")));
                }
                Ok(())
            }.await;
            finish_session(reopened,verified).await
        }).await
    }
}

fn parameters(values: &[Value]) -> Result<Array, DbError> {
    let result = Array::new();
    for value in values {
        let parameter=if value.is_null(){wasm_bindgen::JsValue::NULL}else{serde_wasm_bindgen::to_value(value).map_err(|error|DbError::Decode(error.to_string()))?};
        result.push(&parameter);
    }
    Ok(result)
}

async fn initialize(connection: &DbConnection) -> Result<(), DbError> {
    connection.query(schema::INITIALIZE).await.map_err(|error| js_error("Initializing learning schema",error))?;
    Ok(())
}

async fn read_event(connection: &DbConnection,id: &str) -> Result<Option<String>, DbError> {
    let rows = execute_prepared(connection,schema::READ_EVENT,&parameters(&[Value::String(id.into())])?,"Reading learning event").await?;
    let records: Vec<StoredEvidence> = serde_wasm_bindgen::from_value(rows).map_err(|error| DbError::Decode(error.to_string()))?;
    Ok(records.into_iter().next().map(|row| row.evidence))
}


