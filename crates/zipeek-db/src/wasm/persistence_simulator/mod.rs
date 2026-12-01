use super::rows::table_rows;

use js_sys::Array;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsValue;
use web_sys::Document;

use super::DbError;
use super::error::js_error;
use super::personal_history::HistoryLock;
use super::personal_storage::{PersonalDatabase, finish_session};
use super::prepared::execute_prepared;
use super::session::DbSession;

mod queries;
use queries::*;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct SimulationCheckpoint {
    pub run_id: String,
    pub revision: u32,
    pub verified_after_reopen: bool,
}

#[derive(Deserialize)]
struct StoredCheckpoint {
    run_id: String,
    revision: i32,
    payload: String,
}

#[derive(Clone)]
pub struct PersonalPersistenceSimulator {
    document: Document,
    lock: HistoryLock,
}

impl PersonalPersistenceSimulator {
    pub fn new(document: Document) -> Self {
        Self {
            lock: HistoryLock::new(document.clone()),
            document,
        }
    }

    pub async fn save_and_verify(
        &self,
        run_id: &str,
        revision: u32,
    ) -> Result<SimulationCheckpoint, DbError> {
        if !valid_run_id(run_id) || !(1..=10).contains(&revision) {
            return Err(DbError::Decode(
                "Invalid persistence simulation run or revision".into(),
            ));
        }
        let document = self.document.clone();
        let run_id = run_id.to_owned();
        self.lock
            .run("Running persistence simulation", move || async move {
                save_locked(&document, &run_id, revision).await
            })
            .await
    }

    pub async fn verify_latest(&self) -> Result<Option<SimulationCheckpoint>, DbError> {
        let document = self.document.clone();
        self.lock
            .run(
                "Verifying persisted simulation after reload",
                move || async move { verify_latest_locked(&document).await },
            )
            .await
    }
}

fn valid_run_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 100
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn payload(run_id: &str, revision: u32) -> String {
    format!("simulated-session:{run_id}:revision:{revision}")
}

async fn read_checkpoint(
    session: &DbSession,
    run_id: &str,
) -> Result<SimulationCheckpoint, DbError> {
    let params = Array::new();
    params.push(&JsValue::from_str(run_id));
    let value = execute_prepared(
        &session.connection,
        READ_CHECKPOINT,
        &params,
        "Reading simulator checkpoint",
    )
    .await?;
    let rows: Vec<StoredCheckpoint> = serde_wasm_bindgen::from_value(value)
        .map_err(|error| DbError::Decode(error.to_string()))?;
    let [row] = rows.as_slice() else {
        return Err(DbError::Decode(
            "Simulator checkpoint missing after database reopen".into(),
        ));
    };
    let revision = u32::try_from(row.revision)
        .map_err(|_| DbError::Decode("Invalid simulator revision".into()))?;
    if row.run_id != run_id
        || row.payload != payload(run_id, revision)
        || !(1..=10).contains(&revision)
    {
        return Err(DbError::Decode(
            "Persisted simulator payload mismatch".into(),
        ));
    }
    Ok(SimulationCheckpoint {
        run_id: run_id.to_owned(),
        revision,
        verified_after_reopen: true,
    })
}

async fn save_locked(
    document: &Document,
    run_id: &str,
    revision: u32,
) -> Result<SimulationCheckpoint, DbError> {
    let (database, mut session) = PersonalDatabase::open(document).await?;
    let written = async {
        session
            .connection
            .query(CREATE_TABLE)
            .await
            .map_err(|error| js_error("Creating simulator table", error))?;
        let mut transaction = session.connection.begin_transaction().await?;
        let operation = async {
            let params = Array::new();
            params.push(&JsValue::from_str(run_id));
            params.push(&JsValue::from_f64(revision as f64));
            params.push(&JsValue::from_str(&payload(run_id, revision)));
            execute_prepared(
                transaction.connection(),
                UPSERT_CHECKPOINT,
                &params,
                "Writing simulator revision",
            )
            .await?;
            Ok::<(), DbError>(())
        }
        .await;
        transaction.complete(operation).await?;
        session
            .connection
            .query("CHECKPOINT")
            .await
            .map_err(|error| js_error("Checkpointing simulated session", error))?;
        Ok::<(), DbError>(())
    }
    .await;
    finish_session(session, written).await?;
    let reopened = database.connect().await?;
    let verified = read_checkpoint(&reopened, run_id).await;
    let record = finish_session(reopened, verified).await?;
    if record.revision != revision {
        return Err(DbError::Decode(
            "Stored revision is not the requested revision".into(),
        ));
    }
    Ok(record)
}

async fn verify_latest_locked(
    document: &Document,
) -> Result<Option<SimulationCheckpoint>, DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let checked = async {
        let result = session
            .connection
            .query(TABLE_EXISTS)
            .await
            .map_err(|error| js_error("Checking simulator table", error))?;
        let found = Array::from(
            &table_rows(&result)
                .map_err(|error| js_error("Reading simulator table list", error))?,
        )
        .length()
            != 0;
        if !found {
            return Ok(None);
        }
        let result = session
            .connection
            .query(READ_LATEST)
            .await
            .map_err(|error| js_error("Reading latest persisted simulator session", error))?;
        let rows: Vec<StoredCheckpoint> = serde_wasm_bindgen::from_value(
            table_rows(&result)
                .map_err(|error| js_error("Decoding simulator checkpoint", error))?,
        )
        .map_err(|error| DbError::Decode(error.to_string()))?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        let revision = u32::try_from(row.revision)
            .map_err(|_| DbError::Decode("Invalid persisted simulator revision".into()))?;
        if !valid_run_id(&row.run_id)
            || !(1..=10).contains(&revision)
            || row.payload != payload(&row.run_id, revision)
        {
            return Err(DbError::Decode(
                "Latest simulator checkpoint failed integrity validation".into(),
            ));
        }
        Ok(Some(SimulationCheckpoint {
            run_id: row.run_id.clone(),
            revision,
            verified_after_reopen: true,
        }))
    }
    .await;
    finish_session(session, checked).await
}

#[cfg(test)]
mod tests {
    use super::{payload, valid_run_id};

    #[test]
    fn rejects_invalid_run_ids() {
        assert!(!valid_run_id(""));
        assert!(!valid_run_id("a' OR 1=1"));
        assert!(valid_run_id("018f3e10-1234-789a-bcde-123456789abc"));
    }

    #[test]
    fn payload_is_bound_to_run_and_revision() {
        assert_ne!(payload("first", 1), payload("first", 2));
        assert_ne!(payload("first", 1), payload("second", 1));
    }
}
