use super::duckdb_api::DuckDbConnection;
use super::prepared::execute_prepared;

use js_sys::Array;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use wasm_bindgen::JsValue;
use web_sys::Document;

use super::DbError;
use super::error::js_error;
use super::personal_history::HistoryLock;
use super::personal_storage::{PersonalDatabase, finish_session, run_transaction};
use super::rows::table_rows;

const MAX_BATCH_EVENTS: usize = 256;
const MAX_EVENT_BYTES: usize = 16 * 1024;
const MAX_READ_EVENTS: usize = 2_000_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecognitionRecord {
    pub attempt_id: String,
    pub evidence_json: String,
}

#[derive(Deserialize)]
struct TableName {
    table_name: String,
}

#[derive(Clone)]
pub struct PersonalRecognitionHistory {
    document: Document,
    lock: HistoryLock,
}

impl PersonalRecognitionHistory {
    pub fn new(document: Document) -> Self {
        Self {
            lock: HistoryLock::new(document.clone()),
            document,
        }
    }

    pub async fn append_verified(&self, entries: &[RecognitionRecord]) -> Result<(), DbError> {
        validate_batch(entries)?;
        if entries.is_empty() {
            return Ok(());
        }
        let document = self.document.clone();
        let entries = entries.to_vec();
        self.lock
            .run("Committing recognition evidence", move || async move {
                append_locked(&document, &entries).await
            })
            .await
    }

    pub async fn read_all(&self) -> Result<Vec<RecognitionRecord>, DbError> {
        let document = self.document.clone();
        self.lock
            .run("Reading recognition evidence", move || async move {
                read_locked(&document).await
            })
            .await
    }
}

mod queries;
mod validation;
use queries::*;
use validation::{single_hanzi, valid_attempt_id, validate_batch};

async fn recognition_rows(
    connection: &DuckDbConnection,
) -> Result<Vec<RecognitionRecord>, DbError> {
    let metadata = connection
        .query(TABLE_EXISTS)
        .await
        .map_err(|error| js_error("Checking recognition evidence table", error))?;
    let tables: Vec<TableName> = serde_wasm_bindgen::from_value(
        table_rows(&metadata)
            .map_err(|error| js_error("Reading recognition table metadata", error))?,
    )
    .map_err(|error| DbError::Decode(error.to_string()))?;
    if !tables.iter().any(|table| table.table_name == TABLE_NAME) {
        return Ok(Vec::new());
    }
    let data = connection
        .query(READ_ROWS)
        .await
        .map_err(|error| js_error("Reading recognition evidence rows", error))?;
    let rows: Vec<RecognitionRecord> = serde_wasm_bindgen::from_value(
        table_rows(&data).map_err(|error| js_error("Decoding recognition rows", error))?,
    )
    .map_err(|error| DbError::Decode(error.to_string()))?;
    if rows.len() > MAX_READ_EVENTS {
        return Err(DbError::Decode(
            "Recognition history exceeds safe readback limit".into(),
        ));
    }
    Ok(rows)
}

async fn read_locked(document: &Document) -> Result<Vec<RecognitionRecord>, DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let result = recognition_rows(&session.connection).await;
    finish_session(session, result).await
}

async fn append_locked(document: &Document, entries: &[RecognitionRecord]) -> Result<(), DbError> {
    let (database, session) = PersonalDatabase::open(document).await?;
    let written = async {
        session
            .connection
            .query(CREATE_TABLE)
            .await
            .map_err(|error| js_error("Creating recognition evidence table", error))?;
        run_transaction(
            &session.connection,
            "Committing recognition evidence",
            async {
                for entry in entries {
                    let params = Array::new();
                    params.push(&JsValue::from_str(&entry.attempt_id));
                    params.push(&JsValue::from_str(&entry.evidence_json));
                    execute_prepared(
                        &session.connection,
                        INSERT_EVIDENCE,
                        &params,
                        "Inserting recognition evidence",
                    )
                    .await?;
                }
                Ok::<(), DbError>(())
            },
        )
        .await?;
        session
            .connection
            .query("CHECKPOINT")
            .await
            .map_err(|error| js_error("Checkpointing recognition evidence", error))?;
        Ok::<(), DbError>(())
    }
    .await;
    finish_session(session, written).await?;

    let reopened = database.connect().await?;
    let verified = async {
        let mut stored = Vec::with_capacity(entries.len());
        for entry in entries {
            let params = Array::new();
            params.push(&JsValue::from_str(&entry.attempt_id));
            let result = execute_prepared(
                &reopened.connection,
                VERIFY_EVIDENCE,
                &params,
                "Verifying recognition evidence",
            )
            .await?;
            let rows: Vec<RecognitionRecord> = serde_wasm_bindgen::from_value(result)
                .map_err(|error| DbError::Decode(error.to_string()))?;
            stored.extend(rows);
        }
        verify_readback(entries, &stored)
    }
    .await;
    finish_session(reopened, verified).await
}

fn verify_readback(
    incoming: &[RecognitionRecord],
    stored: &[RecognitionRecord],
) -> Result<(), DbError> {
    let index: HashMap<&str, &str> = stored
        .iter()
        .map(|row| (row.attempt_id.as_str(), row.evidence_json.as_str()))
        .collect();
    for entry in incoming {
        match index.get(entry.attempt_id.as_str()) {
            None => {
                return Err(DbError::Decode(format!(
                    "Recognition attempt {} was not persisted",
                    entry.attempt_id
                )));
            }
            Some(saved) if *saved != entry.evidence_json => {
                return Err(DbError::Decode(format!(
                    "Recognition attempt {} conflicts with stored evidence",
                    entry.attempt_id
                )));
            }
            Some(_) => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str) -> RecognitionRecord {
        RecognitionRecord {
            attempt_id: id.into(),
            evidence_json: format!(
                r#"{{"schema_version":1,"attempt_id":"{id}","character":"学","session":{{"session_id":"session-a","completed":true}},"occurred_at_utc_ms":100,"timezone_iana":"Etc/UTC","timezone_offset_minutes":0,"local_date":"2026-11-12","mistake_allowance":0,"evaluator_id":"reference","assessment_version":"v1","correct":true,"assisted":false,"format":{{"kind":"independent_recall"}}}}"#
            ),
        }
    }

    #[test]
    fn accepts_valid_recognition_evidence() {
        assert!(validate_batch(&[record("attempt-1")]).is_ok());
        assert!(validate_batch(&[record("attempt-1"), record("attempt-1")]).is_ok());
    }

    #[test]
    fn rejects_invalid_identity_and_inconsistent_payload() {
        let mut invalid = record("attempt-1");
        invalid.attempt_id = "../attempt-1".into();
        assert!(validate_batch(&[invalid]).is_err());
        let mut invalid = record("attempt-1");
        invalid.evidence_json = invalid.evidence_json.replace("学", "学习");
        assert!(validate_batch(&[invalid]).is_err());
        let mut invalid = record("attempt-1");
        invalid.evidence_json = invalid.evidence_json.replace("attempt-1", "attempt-2");
        assert!(validate_batch(&[invalid]).is_err());
    }

    #[test]
    fn rejects_conflicting_duplicate_batch_records() {
        let mut conflicting = record("attempt-1");
        conflicting.evidence_json = conflicting
            .evidence_json
            .replace("\"correct\":true", "\"correct\":false");
        assert!(validate_batch(&[record("attempt-1"), conflicting]).is_err());
    }

    #[test]
    fn verifies_existing_retries_and_missing_or_conflicting_readback() {
        let existing = record("attempt-1");
        assert!(verify_readback(&[existing.clone()], &[existing.clone()]).is_ok());
        assert!(verify_readback(&[existing.clone()], &[]).is_err());
        let mut changed = existing.clone();
        changed.evidence_json.push(' ');
        assert!(verify_readback(&[existing], &[changed]).is_err());
    }

    #[test]
    fn rejects_oversized_batches_and_events() {
        assert!(validate_batch(&vec![record("attempt-1"); MAX_BATCH_EVENTS + 1]).is_err());
        let mut oversized = record("attempt-1");
        oversized.evidence_json = "x".repeat(MAX_EVENT_BYTES + 1);
        assert!(validate_batch(&[oversized]).is_err());
    }
}
