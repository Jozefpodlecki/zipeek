use js_sys::Array;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use wasm_bindgen::JsValue;
use web_sys::Document;

use super::browser_api::method;
use super::browser_lock::{BrowserLockError, BrowserLockService, LockManager};
use super::duckdb_api::{AccessMode, DuckDbModule};
use super::private_storage::{PrivateStorage, PrivateStorageError};
use super::rows::table_rows;
use super::session::DbSession;
use super::{Arrow, BaseBundle, DbError, error::js_error};

const PROBE_PATH: &str = "opfs://zipeek-personal-probe.duckdb";
const PROBE_LOCK_NAME: &str = "zipeek-personal-db-probe";

#[derive(Debug, Error)]
pub enum ProbeError {
    #[error(transparent)]
    Lock(#[from] BrowserLockError),
    #[error(transparent)]
    Storage(#[from] PrivateStorageError),
    #[error("Probe database operation failed: {0}")]
    Database(#[from] DbError),
    #[error("Secure probe token generation is unavailable")]
    TokenUnavailable,
    #[error("Fresh database did not return the expected compatibility setting and value")]
    InvalidCompatibility,
    #[error("Committed probe record was not recovered after reopening")]
    ReadBack,
    #[error("Invalid persisted probe count")]
    InvalidCount,
    #[error("Reopened probe did not report storage metadata")]
    MissingMetadata,
    #[error("Reopened probe did not expose a persisted storage version: {0}")]
    MissingStorageVersion(String),
    #[error("Probe row decoding failed: {0}")]
    Decode(#[from] serde_wasm_bindgen::Error),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProbeReport {
    pub path: String,
    pub total_runs: u64,
    pub storage_tags: String,
    pub engine: String,
    pub fresh_database_setting: String,
}

impl ProbeReport {
    pub fn message(&self) -> String {
        format!(
            "Fresh WASM database created and queried (compatibility setting: {}). Writable OPFS probe passed: record survived shutdown and reopen. {} run(s) in isolated storage. Engine: {}. Actual stored file tags: {}. No learning records were changed.",
            self.fresh_database_setting, self.total_runs, self.engine, self.storage_tags
        )
    }
}

pub struct PersonalDbProbe;

impl PersonalDbProbe {
    pub async fn run(document: &Document) -> Result<ProbeReport, ProbeError> {
        let window = document
            .default_view()
            .ok_or(PrivateStorageError::Unavailable)?;
        if !window.is_secure_context() {
            return Err(PrivateStorageError::Unavailable.into());
        }
        PrivateStorage::new(window.navigator().storage())?;
        let manager = LockManager::from_navigator(&window.navigator())?;
        let locks = BrowserLockService::new(manager);
        let document = document.clone();
        locks
            .try_exclusive(PROBE_LOCK_NAME, move || async move {
                run_round_trip(&document).await
            })
            .await
    }
}

async fn run_round_trip(document: &Document) -> Result<ProbeReport, ProbeError> {
    let bundle = BaseBundle::browser_default(document).map_err(DbError::from)?;
    let arrow_url = bundle.module_url("arrow.mjs").map_err(DbError::from)?;
    let _arrow = Arrow::load(&arrow_url).await?;
    let module_url = bundle
        .module_url("duckdb-browser.mjs")
        .map_err(DbError::from)?;
    let module = DuckDbModule::load(&module_url)
        .await
        .map_err(|error| js_error("Loading probe DuckDB module", error))?;
    let window = document
        .default_view()
        .ok_or(ProbeError::TokenUnavailable)?;
    let crypto = window
        .crypto()
        .map_err(|error| js_error("Accessing browser crypto", error))?;
    method(crypto.as_ref(), "randomUUID").map_err(|_| ProbeError::TokenUnavailable)?;
    let token = crypto.random_uuid();

    let fresh = DbSession::open(
        &module,
        &bundle.base.main_module,
        &bundle.base.main_worker,
        ":memory:",
        AccessMode::ReadWrite,
        None,
    )
    .await?;
    let fresh_result = async {
        execute_query(&fresh, "CREATE TABLE compatibility_probe (value INTEGER)").await?;
        execute_query(&fresh, "INSERT INTO compatibility_probe VALUES (42)").await?;
        let rows = execute_query(
            &fresh,
            "SELECT current_setting('storage_compatibility_version') AS compatibility, CAST(value AS INTEGER) AS value FROM compatibility_probe",
        )
        .await?;
        let rows: Vec<FreshCompatibilityRow> = serde_wasm_bindgen::from_value(rows)?;
        let Some(row) = rows.into_iter().next() else {
            return Err(ProbeError::InvalidCompatibility);
        };
        if row.value != 42 || row.compatibility.trim().is_empty() {
            return Err(ProbeError::InvalidCompatibility);
        }
        Ok::<String, ProbeError>(row.compatibility)
    }
    .await;
    let fresh_closed = fresh.close().await;
    let fresh_setting = fresh_result?;
    fresh_closed?;

    let first = DbSession::open(
        &module,
        &bundle.base.main_module,
        &bundle.base.main_worker,
        PROBE_PATH,
        AccessMode::ReadWrite,
        None,
    )
    .await?;
    let written = async {
        execute_query(
            &first,
            "CREATE TABLE IF NOT EXISTS probe_events (token VARCHAR PRIMARY KEY)",
        )
        .await?;
        execute_prepared(&first, "INSERT INTO probe_events VALUES (?)", &token).await?;
        execute_query(&first, "CHECKPOINT").await?;
        Ok::<(), DbError>(())
    }
    .await;
    let first_closed = first.close().await;
    written?;
    first_closed?;

    let second = DbSession::open(
        &module,
        &bundle.base.main_module,
        &bundle.base.main_worker,
        PROBE_PATH,
        AccessMode::ReadWrite,
        None,
    )
    .await?;
    let verified = async {
        let rows = execute_prepared(
            &second,
            "SELECT token FROM probe_events WHERE token = ?",
            &token,
        )
        .await?;
        let rows: Vec<TokenRow> = serde_wasm_bindgen::from_value(rows)?;
        if rows.len() != 1 || rows[0].token != token {
            return Err(ProbeError::ReadBack);
        }
        let rows = execute_query(
            &second,
            "SELECT CAST(count(*) AS DOUBLE) AS total FROM probe_events",
        )
        .await?;
        let rows: Vec<CountRow> = serde_wasm_bindgen::from_value(rows)?;
        let total = rows
            .first()
            .map(|row| row.total)
            .filter(|total| {
                total.is_finite()
                    && *total >= 1.0
                    && *total <= 9_007_199_254_740_991.0
                    && total.fract() == 0.0
            })
            .ok_or(ProbeError::InvalidCount)?;
        let metadata = execute_query(
            &second,
            "SELECT version() AS engine, CAST(tags AS VARCHAR) AS storage_tags FROM duckdb_databases() WHERE database_name = current_database()",
        )
        .await?;
        let metadata: Vec<StorageTagRow> = serde_wasm_bindgen::from_value(metadata)?;
        let metadata = metadata.into_iter().next().ok_or(ProbeError::MissingMetadata)?;
        if !metadata.storage_tags.contains("storage_version") {
            return Err(ProbeError::MissingStorageVersion(metadata.storage_tags));
        }
        Ok::<ProbeReport, ProbeError>(ProbeReport {
            path: PROBE_PATH.to_owned(),
            total_runs: total as u64,
            storage_tags: metadata.storage_tags,
            engine: metadata.engine,
            fresh_database_setting: fresh_setting,
        })
    }
    .await;
    let second_closed = second.close().await;
    let report = verified?;
    second_closed?;
    Ok(report)
}

async fn execute_query(session: &DbSession, sql: &str) -> Result<JsValue, DbError> {
    let table = session
        .connection
        .query(sql)
        .await
        .map_err(|error| js_error("Executing probe query", error))?;
    table_rows(&table).map_err(|error| js_error("Converting probe rows", error))
}

async fn execute_prepared(session: &DbSession, sql: &str, token: &str) -> Result<JsValue, DbError> {
    let parameters = Array::new();
    parameters.push(&JsValue::from_str(token));
    session
        .connection
        .execute_prepared(sql, &parameters, "Executing probe statement")
        .await
        .map_err(DbError::from)
}

#[derive(Deserialize)]
struct TokenRow {
    token: String,
}

#[derive(Deserialize)]
struct CountRow {
    total: f64,
}

#[derive(Deserialize)]
struct StorageTagRow {
    engine: String,
    storage_tags: String,
}

#[derive(Deserialize)]
struct FreshCompatibilityRow {
    compatibility: String,
    value: i32,
}

#[cfg(test)]
mod tests {
    use super::ProbeReport;

    #[test]
    fn storage_probe_report_preserves_actual_versions() {
        let report = ProbeReport {
            path: "opfs://probe.duckdb".into(),
            total_runs: 2,
            storage_tags: "{'storage_version': 'v1.4.0'}".into(),
            engine: "v1.4.3".into(),
            fresh_database_setting: "v1.4.0".into(),
        };
        let encoded = serde_json::to_string(&report).unwrap();
        let decoded: ProbeReport = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, report);
    }
}
