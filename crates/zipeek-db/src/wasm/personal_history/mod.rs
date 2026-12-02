use js_sys::{Array, ArrayBuffer, Promise, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use crate::contracts::validate_learning_snapshot_size;
use super::browser_api::{args, call, property};
use serde::Deserialize;
use serde_json::Value;
use web_sys::Document;

use super::duckdb_api::DbConnection;
use super::error::js_error;
use super::personal_storage::{PersonalDatabase, finish_session};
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
                let rows = session.connection.execute_prepared( &plan.sql, &params, "Querying learning data").await?;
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

    pub async fn word_sets(&self) -> Result<Option<Vec<crate::word_sets::UserWordSet>>, DbError> {
        let document = self.document.clone();
        self.lock.run("Reading Word Sets", move || async move {
            let (_, session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                read_word_sets(&session.connection).await
            }.await;
            finish_session(session, result).await
        }).await
    }

    pub async fn replace_word_sets(&self, change: crate::word_sets::ReplaceWordSets) -> Result<(), DbError> {
        let statements = change.statements().map_err(DbError::Decode)?;
        let document = self.document.clone();
        self.lock.run("Writing Word Sets", move || async move {
            let (database, mut session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                let mut transaction = session.connection.begin_transaction().await?;
                let operation = async {
                    change.check_current(&read_word_sets(transaction.connection()).await?).map_err(DbError::Decode)?;
                    for statement in statements {
                        transaction.connection().execute_prepared(statement.sql, &parameters(&statement.parameters)?, "Writing Word Set records").await?;
                    }
                    if read_word_sets(transaction.connection()).await? != change.replacement {
                        return Err(DbError::Decode("Word Set transaction read-back mismatch".into()));
                    }
                    Ok(())
                }.await;
                transaction.complete(operation).await?;
                session.connection.query("CHECKPOINT").await.map_err(|error| js_error("Checkpointing Word Sets", error))?;
                Ok(())
            }.await;
            finish_session(session, result).await?;
            let reopened = database.connect().await?;
            let verified = async {
                if read_word_sets(&reopened.connection).await? != change.replacement {
                    return Err(DbError::Decode("Word Set commit read-back mismatch".into()));
                }
                Ok(())
            }.await;
            finish_session(reopened, verified).await
        }).await
    }

    pub async fn erase(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE).await
    }

    pub async fn erase_progress(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE_PROGRESS).await
    }

    async fn erase_statements(&self, statements: &'static str) -> Result<(), DbError> {
        let document = self.document.clone();
        self.lock.run("Erasing learning data", move || async move {
            let (_, mut session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                let mut transaction = session.connection.begin_transaction().await?;
                let operation = transaction.connection().query(statements).await
                    .map_err(|error| js_error("Erasing learning events", error))
                    .map(|_| ());
                transaction.complete(operation).await?;
                session.connection.query("CHECKPOINT").await.map_err(|error| js_error("Checkpointing learning data",error))?;
                Ok(())
            }.await;
            finish_session(session,result).await
        }).await
    }

    pub async fn export_snapshot(&self) -> Result<Vec<u8>, DbError> {
        let document = self.document.clone();
        self.lock.run("Exporting learning database", move || async move {
            let (_, session) = PersonalDatabase::open(&document).await?;
            let result = async {
                initialize(&session.connection).await?;
                session.connection.query("CHECKPOINT").await
                    .map_err(|error| js_error("Checkpointing learning database", error))?;
                Ok(())
            }.await;
            finish_session(session, result).await?;
            read_snapshot_bytes(&document).await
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
                        transaction.connection().execute_prepared(statement.sql,&parameters(&statement.parameters)?,"Recording learning evidence").await?;
                    }
                    let event = zipeek_pedagogy::learning::LearningEvent::decode(&evidence).map_err(|error|DbError::Decode(error.to_string()))?;
                    for item in crate::learning::projection::affected_items(&event) {
                        let raw = transaction.connection().execute_prepared(schema::ITEM_RECOGNITION_EVIDENCE,&parameters(&[Value::String(item.domain().into()),Value::String(item.key())])?,"Reading recognition evidence").await?;
                        let rows = serde_wasm_bindgen::from_value(raw).map_err(|error|DbError::Decode(error.to_string()))?;
                        let values = crate::learning::projection::project_rows(&item,rows,event.completed_at.utc_ms).map_err(DbError::Decode)?;
                        transaction.connection().execute_prepared(schema::SAVE_RECOGNITION,&parameters(&values)?,"Saving recognition projection").await?;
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

async fn snapshot_call(object: &JsValue, name: &str, values: &[JsValue]) -> Result<JsValue, DbError> {
    let value = call(object, name, &args(values)).map_err(|error| js_error("Opening learning snapshot", error))?;
    JsFuture::from(Promise::resolve(&value)).await.map_err(|error| js_error("Reading learning snapshot", error))
}

async fn read_snapshot_bytes(document: &Document) -> Result<Vec<u8>, DbError> {
    let window = document.default_view().ok_or_else(|| DbError::Decode("Missing learning database window".into()))?;
    let navigator = property(window.as_ref(), "navigator").map_err(|error| js_error("Locating private storage", error))?;
    let storage = property(&navigator, "storage").map_err(|error| js_error("Locating private storage", error))?;
    let root = snapshot_call(&storage, "getDirectory", &[]).await?;
    let name = super::personal_storage::PERSONAL_DATABASE_PATH.strip_prefix("opfs://")
        .ok_or_else(|| DbError::Decode("Invalid personal database path".into()))?;
    let handle = snapshot_call(&root, "getFileHandle", &[JsValue::from_str(name)]).await?;
    let file = snapshot_call(&handle, "getFile", &[]).await?;
    let size = property(&file, "size").map_err(|error| js_error("Reading snapshot size", error))?
        .as_f64().filter(|value| value.is_finite() && *value >= 0.0 && value.fract() == 0.0)
        .ok_or_else(|| DbError::Decode("Invalid learning snapshot size".into()))? as u64;
    validate_learning_snapshot_size(size).map_err(DbError::Decode)?;
    let buffer = snapshot_call(&file, "arrayBuffer", &[]).await?.dyn_into::<ArrayBuffer>()
        .map_err(|_| DbError::Decode("Invalid learning snapshot buffer".into()))?;
    let bytes = Uint8Array::new(buffer.as_ref());
    if u64::from(bytes.length()) != size {
        return Err(DbError::Decode("Personal database changed during snapshot".into()));
    }
    Ok(bytes.to_vec())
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
    let rows = connection.execute_prepared(schema::READ_EVENT,&parameters(&[Value::String(id.into())])?,"Reading learning event").await?;
    let records: Vec<StoredEvidence> = serde_wasm_bindgen::from_value(rows).map_err(|error| DbError::Decode(error.to_string()))?;
    Ok(records.into_iter().next().map(|row| row.evidence))
}



async fn read_word_sets(connection: &DbConnection) -> Result<Option<Vec<crate::word_sets::UserWordSet>>, DbError> {
    use crate::word_sets::{self, READ_STATE, READ_SETS, READ_MEMBERS};
    async fn rows<T: serde::de::DeserializeOwned>(connection: &DbConnection, sql: &str) -> Result<Vec<T>, DbError> {
        let raw = connection.execute_prepared(sql, &Array::new(), "Reading Word Set records").await?;
        serde_wasm_bindgen::from_value(raw).map_err(|error| DbError::Decode(error.to_string()))
    }
    word_sets::assemble(rows(connection, READ_STATE).await?, rows(connection, READ_SETS).await?, rows(connection, READ_MEMBERS).await?).map_err(DbError::Decode)
}
