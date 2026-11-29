use super::duckdb_api::DuckDbConnection;
use super::prepared::execute_prepared;

use js_sys::Array;
use serde::Deserialize;
use wasm_bindgen::JsValue;
use web_sys::Document;

use super::DbError;
use super::error::js_error;
use super::personal_storage::{PersonalDatabase, finish_session, run_transaction};
use super::rows::table_rows;
use crate::{PracticeOutcomeSummary, contracts::HistoryRow};

const MAX_EVIDENCE_BYTES: usize = 512 * 1024;
const MAX_HISTORY_ROWS: usize = 100_000;

mod history_lock;
mod queries;
mod validation;

pub(super) use history_lock::HistoryLock;
use queries::*;
use validation::valid_identifier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryRows(Vec<HistoryRow>);

impl IntoIterator for HistoryRows {
    type Item = HistoryRow;
    type IntoIter = std::vec::IntoIter<HistoryRow>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl HistoryRows {
    pub fn as_slice(&self) -> &[HistoryRow] {
        &self.0
    }

    pub fn into_vec(self) -> Vec<HistoryRow> {
        self.0
    }

    fn validated(rows: Vec<HistoryRow>) -> Result<Self, DbError> {
        if rows.len() > MAX_HISTORY_ROWS {
            return Err(DbError::Decode("Too many Practice history records".into()));
        }
        PracticeOutcomeSummary::from_evidence_rows(
            rows.iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )?;
        Ok(Self(rows))
    }
}

#[derive(Deserialize)]
struct StoredEvidence {
    evidence: String,
}

#[derive(Deserialize)]
struct StoredSessionCount {
    session_count: String,
}

#[derive(Clone)]
pub struct PersonalLearningHistory {
    document: Document,
    lock: HistoryLock,
}

impl PersonalLearningHistory {
    pub fn new(document: Document) -> Self {
        Self {
            lock: HistoryLock::new(document.clone()),
            document,
        }
    }

    pub async fn recorded_outcome_summary(&self) -> Result<PracticeOutcomeSummary, DbError> {
        let document = self.document.clone();
        self.lock
            .run(
                "Summarizing Practice learning history",
                move || async move { summary_locked(&document).await },
            )
            .await
    }

    pub async fn recorded_rows(&self) -> Result<HistoryRows, DbError> {
        let document = self.document.clone();
        self.lock
            .run("Reading personal learning history", move || async move {
                rows_locked(&document).await
            })
            .await
    }

    pub async fn recorded_session_count(&self) -> Result<u64, DbError> {
        let document = self.document.clone();
        self.lock
            .run("Reading personal learning history", move || async move {
                count_locked(&document).await
            })
            .await
    }

    pub async fn erase(&self) -> Result<(), DbError> {
        let document = self.document.clone();
        self.lock
            .run("Deleting personal learning history", move || async move {
                erase_locked(&document).await
            })
            .await
    }

    pub async fn commit(&self, session_id: &str, evidence: &str) -> Result<(), DbError> {
        if !valid_identifier(session_id)
            || evidence.len() > MAX_EVIDENCE_BYTES
            || evidence.is_empty()
        {
            return Err(DbError::Decode(
                "Invalid learning evidence identifier or size".into(),
            ));
        }
        let document = self.document.clone();
        let session_id = session_id.to_owned();
        let evidence = evidence.to_owned();
        self.lock
            .run("Committing personal learning history", move || async move {
                commit_locked(&document, &session_id, &evidence).await
            })
            .await
    }
}

async fn history_table_exists(
    connection: &DuckDbConnection,
) -> Result<bool, DbError> {
    let tables = connection
        .query(HISTORY_TABLE_EXISTS)
        .await
        .map_err(|error| js_error("Checking learning history table", error))?;
    Ok(Array::from(
        &table_rows(&tables).map_err(|error| js_error("Reading history table metadata", error))?,
    )
    .length()
        != 0)
}

async fn history_rows(
    connection: &DuckDbConnection,
) -> Result<HistoryRows, DbError> {
    let result = connection
        .query(READ_HISTORY_ROWS)
        .await
        .map_err(|error| js_error("Reading Practice history", error))?;
    let rows: Vec<HistoryRow> = serde_wasm_bindgen::from_value(
        table_rows(&result).map_err(|error| js_error("Decoding Practice history", error))?,
    )
    .map_err(|error| DbError::Decode(error.to_string()))?;
    HistoryRows::validated(rows)
}

async fn summary_locked(document: &Document) -> Result<PracticeOutcomeSummary, DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let connection = &session.connection;
    let summarized = async {
        if !history_table_exists(connection).await? {
            return Ok(PracticeOutcomeSummary::default());
        }
        let rows = history_rows(connection).await?;
        PracticeOutcomeSummary::from_evidence_rows(
            rows.as_slice()
                .iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )
        .map_err(DbError::from)
    }
    .await;
    finish_session(session, summarized).await
}

async fn rows_locked(document: &Document) -> Result<HistoryRows, DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let connection = &session.connection;
    let fetched = async {
        if !history_table_exists(connection).await? {
            return Ok(HistoryRows(Vec::new()));
        }
        history_rows(connection).await
    }
    .await;
    finish_session(session, fetched).await
}

async fn count_locked(document: &Document) -> Result<u64, DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let connection = &session.connection;
    let counted = async {
        if !history_table_exists(connection).await? {
            return Ok(0);
        }
        let result = connection
            .query(COUNT_HISTORY_ROWS)
            .await
            .map_err(|error| js_error("Counting Practice history records", error))?;
        let rows: Vec<StoredSessionCount> = serde_wasm_bindgen::from_value(
            table_rows(&result)
                .map_err(|error| js_error("Reading Practice history count", error))?,
        )
        .map_err(|error| DbError::Decode(error.to_string()))?;
        let [row] = rows.as_slice() else {
            return Err(DbError::Decode(
                "Unexpected Practice history count response".into(),
            ));
        };
        row.session_count
            .parse::<u64>()
            .map_err(|_| DbError::Decode("Invalid Practice history count".into()))
    }
    .await;
    finish_session(session, counted).await
}

async fn erase_locked(document: &Document) -> Result<(), DbError> {
    let (_, session) = PersonalDatabase::open(document).await?;
    let connection = &session.connection;
    let erased = async {
        run_transaction(connection, "Deleting personal learning history", async {
            connection
                .query(DROP_PRACTICE_SESSIONS)
                .await
                .map_err(|error| js_error("Erasing learning history", error))?;
            connection
                .query(DROP_RECOGNITION_EVIDENCE)
                .await
                .map_err(|error| js_error("Erasing recognition evidence", error))?;
            connection
                .query(DROP_PERSISTENCE_SIMULATOR)
                .await
                .map_err(|error| js_error("Erasing simulator checkpoints", error))?;
            Ok::<(), DbError>(())
        })
        .await?;
        connection
            .query(CHECKPOINT_DATABASE)
            .await
            .map_err(|error| js_error("Checkpointing learning history deletion", error))?;
        Ok::<(), DbError>(())
    }
    .await;
    finish_session(session, erased).await
}

async fn commit_locked(document: &Document, id: &str, evidence: &str) -> Result<(), DbError> {
    let (database, session) = PersonalDatabase::open(document).await?;
    let connection = &session.connection;
    let written = async {
        connection
            .query(CREATE_PRACTICE_SESSIONS)
            .await
            .map_err(|error| js_error("Creating learning history table", error))?;
        let params = Array::new();
        params.push(&JsValue::from_str(id));
        params.push(&JsValue::from_str(evidence));
        execute_prepared(
            connection,
            INSERT_PRACTICE_SESSION,
            &params,
            "Saving learning history session",
        )
        .await?;
        connection
            .query(CHECKPOINT_DATABASE)
            .await
            .map_err(|error| js_error("Checkpointing learning history", error))?;
        Ok::<(), DbError>(())
    }
    .await;
    finish_session(session, written).await?;

    let reopened = database.connect().await?;
    let verified = async {
        let params = Array::new();
        params.push(&JsValue::from_str(id));
        let result = execute_prepared(
            &reopened.connection,
            VERIFY_PRACTICE_SESSION,
            &params,
            "Verifying committed learning history",
        ).await?;
        let rows: Vec<StoredEvidence> = serde_wasm_bindgen::from_value(result)
            .map_err(|error| DbError::Decode(error.to_string()))?;
        if rows.len() != 1 || rows[0].evidence != evidence {
            return Err(DbError::Decode("Learning history session conflicts with an existing record or could not be verified".into()));
        }
        Ok::<(), DbError>(())
    }.await;
    finish_session(reopened, verified).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_rows_are_iterable_without_leaking_storage_representation() {
        let rows = HistoryRows(vec![]);
        assert!(rows.as_slice().is_empty());
        assert_eq!(rows.into_iter().count(), 0);
    }

    #[test]
    fn history_rows_reject_invalid_evidence() {
        let rows = vec![HistoryRow {
            session_id: "123e4567-e89b-42d3-a456-426614174000".into(),
            evidence: "not-json".into(),
        }];
        assert!(HistoryRows::validated(rows).is_err());
    }

    #[test]
    fn history_count_requires_valid_unsigned_integer() {
        assert_eq!(validation::parse_session_count(Some("0")).unwrap(), 0);
        assert_eq!(
            validation::parse_session_count(Some("18446744073709551615")).unwrap(),
            u64::MAX
        );
        assert!(validation::parse_session_count(Some("-1")).is_err());
        assert!(validation::parse_session_count(Some("1.5")).is_err());
        assert!(validation::parse_session_count(None).is_err());
    }

    #[test]
    fn only_uuid_identifiers_are_accepted() {
        assert!(valid_identifier("123e4567-e89b-42d3-a456-426614174000"));
        assert!(!valid_identifier("' OR 1=1 --"));
        assert!(!valid_identifier("123e4567-e89b-42d3-a456-42661417400!"));
    }
}
