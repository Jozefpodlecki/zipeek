use crate::native::{Connection, DatabaseSession, QueryParameters, TransactionFailure};
use crate::refinement::{
    Claim, JobOutcome, QueueStatus, RawKey, RefinementHistory, RefinementRequest,
    SOURCE_MUTATION_BLOCKED_REASON,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::{NativeRefinementError, error::invalid, sql};

#[derive(Deserialize)]
struct RunningClaim {
    entry_id: Option<u32>,
    revision: u64,
}

#[derive(Deserialize)]
struct CountRow {
    count: u64,
}

#[derive(Deserialize)]
struct ClaimCandidate {
    target: String,
    entry_id: Option<u32>,
    snapshot_id: Option<u32>,
    record_id: Option<u32>,
    attempts: u32,
}

#[derive(Deserialize)]
struct RevisionRow {
    revision: u64,
}

pub struct RefinementRepository<'a>(DatabaseSession<'a>);

impl<'a> RefinementRepository<'a> {
    pub fn new(connection: &'a Connection) -> Self {
        Self(DatabaseSession::new(connection))
    }

    pub(super) fn rows(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<Vec<Value>, NativeRefinementError> {
        self.read(sql, parameters)
    }

    pub(super) fn read<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<Vec<T>, NativeRefinementError> {
        Ok(self.0.read_rows(sql, parameters, Some(256))?)
    }

    pub(super) fn execute(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<(), NativeRefinementError> {
        self.0.execute_with(sql, parameters)?;
        Ok(())
    }

    pub(super) fn one(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<Value, NativeRefinementError> {
        self.read_one(sql, parameters)
    }

    pub(super) fn read_one<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: QueryParameters<'_>,
    ) -> Result<T, NativeRefinementError> {
        let rows = self.read(sql, parameters)?;
        let mut rows = rows.into_iter();
        let row = rows.next().ok_or(NativeRefinementError::Conflict)?;
        if rows.next().is_some() {
            return Err(invalid("expected exactly one refinement row"));
        }
        Ok(row)
    }

    pub(super) fn transaction<T>(
        &self,
        operation: impl FnOnce() -> Result<T, NativeRefinementError>,
    ) -> Result<T, NativeRefinementError> {
        self.0
            .with_transaction(|_| operation())
            .map_err(|error| match error {
                TransactionFailure::Operation(error) => error,
                error => NativeRefinementError::Transaction(Box::new(error)),
            })
    }

    pub(super) fn claim_matches(&self, claim: &Claim) -> Result<(), NativeRefinementError> {
        let row: RunningClaim = self.read_one(
            sql::RUNNING_CLAIM,
            QueryParameters::new(&[&claim.target, &claim.attempt]),
        )?;
        if row.entry_id != claim.entry_id || row.revision != claim.revision {
            return Err(NativeRefinementError::Conflict);
        }
        Ok(())
    }

    fn prepared(&self) -> Result<bool, NativeRefinementError> {
        let row: CountRow = self.read_one(sql::PREPARED, QueryParameters::EMPTY)?;
        Ok(row.count == 1)
    }

    pub(super) fn prepare(&self) -> Result<(), NativeRefinementError> {
        self.transaction(|| {
            for statement in include_str!("schema.sql")
                .split(';')
                .map(str::trim)
                .filter(|statement| !statement.is_empty())
            {
                self.0.execute(statement)?;
            }
            self.execute(sql::SEED_REVISIONS, QueryParameters::EMPTY)?;
            self.execute(sql::SEED_ENTRY_JOBS, QueryParameters::EMPTY)?;
            self.execute(
                sql::SEED_SOURCE_JOBS,
                QueryParameters::new(&[&SOURCE_MUTATION_BLOCKED_REASON]),
            )
        })
    }

    pub(super) fn initialize(&self) -> Result<(), NativeRefinementError> {
        if !self.prepared()? {
            self.prepare()?;
        }
        self.transaction(|| {
            self.execute(sql::INTERRUPT_ATTEMPTS, QueryParameters::EMPTY)?;
            self.execute(
                sql::BLOCK_SOURCE_JOBS,
                QueryParameters::new(&[&SOURCE_MUTATION_BLOCKED_REASON]),
            )?;
            self.execute(sql::RECOVER_JOBS, QueryParameters::EMPTY)?;
            Ok(())
        })
    }

    pub fn handle(&self, request: RefinementRequest) -> Result<Value, NativeRefinementError> {
        match request {
            RefinementRequest::Initialize => {
                self.initialize()?;
                Ok(json!({"initialized":true}))
            }
            RefinementRequest::Prepare => {
                if !self.prepared()? {
                    self.prepare()?;
                }
                Ok(Value::Null)
            }
            RefinementRequest::Status => {
                if self.prepared()? {
                    self.status()
                } else {
                    Ok(serde_json::to_value(QueueStatus {
                        available: true,
                        ..Default::default()
                    })?)
                }
            }
            RefinementRequest::Claim { max_attempts } => self.claim(max_attempts),
            RefinementRequest::ClaimEntry {
                max_attempts,
                entry_id,
            } => self.claim_selected(max_attempts, Some(entry_id)),
            RefinementRequest::Entry { entry_id } => self.entry(entry_id),
            RefinementRequest::Raw { key } => self.one(
                sql::RAW_RECORD,
                QueryParameters::new(&[&key.snapshot_id, &key.record_id]),
            ),
            RefinementRequest::Search { query } => Ok(json!(
                self.rows(sql::SEARCH_HEADWORDS, QueryParameters::new(&[&query]))?
            )),
            RefinementRequest::Categories { query } => Ok(json!(
                self.rows(sql::SEARCH_CATEGORIES, QueryParameters::new(&[&query]))?
            )),
            RefinementRequest::Grammar { query } => Ok(json!(
                self.rows(sql::SEARCH_GRAMMAR, QueryParameters::new(&[&query]))?
            )),
            RefinementRequest::History { request } => {
                if self.prepared()? {
                    self.history(request)
                } else {
                    Ok(serde_json::to_value(RefinementHistory::default())?)
                }
            }
            RefinementRequest::Commit {
                claim,
                changes,
                attribution,
                latency_ms,
            } => self.commit(&claim, changes, attribution, latency_ms),
            RefinementRequest::Finish {
                claim,
                state,
                error,
                retry_after_ms,
                latency_ms,
            } => self.transaction(|| {
                self.claim_matches(&claim)?;
                let interrupted = matches!(state, JobOutcome::Interrupted);
                let attempt_state = state.code();
                let state = if interrupted {
                    "pending"
                } else {
                    attempt_state
                };
                if interrupted {
                    self.execute(
                        sql::EXTEND_RETRY_BUDGET,
                        QueryParameters::new(&[&claim.target]),
                    )?;
                }
                let error = error
                    .as_deref()
                    .map(|error| error.chars().take(1024).collect::<String>());
                let delay = retry_after_ms.min(300_000) as i64;
                self.execute(
                    sql::FINISH_JOB,
                    QueryParameters::new(&[&state, &error, &delay, &claim.target]),
                )?;
                self.execute(
                    sql::FINISH_ATTEMPT,
                    QueryParameters::new(&[
                        &attempt_state,
                        &error,
                        &latency_ms,
                        &claim.target,
                        &claim.attempt,
                    ]),
                )?;
                Ok(json!({"state":state}))
            }),
            RefinementRequest::Event {
                claim,
                stage,
                payload,
            } => {
                self.claim_matches(&claim)?;
                let payload: String = payload.chars().take(8192).collect();
                let stage: String = stage.chars().take(64).collect();
                self.execute(
                    sql::INSERT_EVENT,
                    QueryParameters::new(&[&claim.target, &claim.attempt, &stage, &payload]),
                )?;
                self.execute(sql::TOUCH_JOB, QueryParameters::new(&[&claim.target]))?;
                self.execute(sql::PRUNE_EVENTS, QueryParameters::EMPTY)?;
                Ok(json!({"recorded":true}))
            }
            RefinementRequest::Retry { target } => {
                self.execute(sql::RETRY_JOBS, QueryParameters::new(&[&target]))?;
                Ok(json!({"retry_requested":true}))
            }
            RefinementRequest::Enqueue { entry_id, priority } => {
                let entry = self.one(sql::REVIEW_STATUS, QueryParameters::new(&[&entry_id]))?;
                if entry["review_status"] != "pending"
                    || !self
                        .rows(sql::AUTHORED_ENTRY, QueryParameters::new(&[&entry_id]))?
                        .is_empty()
                {
                    return Err(NativeRefinementError::Protected);
                }
                let target = format!("entry:{entry_id}");
                self.execute(
                    sql::ENQUEUE_JOB,
                    QueryParameters::new(&[&target, &entry_id, &priority]),
                )?;
                Ok(json!({"target":target}))
            }
            RefinementRequest::Priority { target, priority } => {
                self.execute(
                    sql::SET_PRIORITY,
                    QueryParameters::new(&[&priority, &target]),
                )?;
                Ok(json!({"priority":priority}))
            }
            RefinementRequest::Revert { change_id } => self.revert(change_id),
        }
    }

    pub(super) fn claim(&self, max_attempts: u32) -> Result<Value, NativeRefinementError> {
        self.claim_selected(max_attempts, None)
    }

    fn claim_selected(
        &self,
        max_attempts: u32,
        entry_id: Option<u32>,
    ) -> Result<Value, NativeRefinementError> {
        if !(1..=10).contains(&max_attempts) {
            return Err(invalid("attempt budget must be 1 to 10"));
        }
        self.transaction(|| {
            match entry_id {
                Some(id) => self.execute(sql::EXHAUST_ENTRY_JOB, QueryParameters::new(&[&max_attempts, &id]))?,
                None => self.execute(sql::EXHAUST_JOBS, QueryParameters::new(&[&max_attempts]))?,
            }
            let candidates: Vec<ClaimCandidate> = match entry_id {
                Some(id) => self.read(
                    sql::CLAIM_ENTRY_CANDIDATE,
                    QueryParameters::new(&[&max_attempts, &id]),
                )?,
                None => self.read(sql::CLAIM_CANDIDATE, QueryParameters::new(&[&max_attempts]))?,
            };
            let Some(row) = candidates.first() else {
                return Ok(Value::Null);
            };
            let target = row.target.as_str();
            let entry_id = row.entry_id;
            let revision = if let Some(id) = entry_id {
                self.read_one::<RevisionRow>(sql::ENTRY_REVISION, QueryParameters::new(&[&id]))?
                    .revision
            } else {
                0
            };
            let attempt = row
                .attempts
                .checked_add(1)
                .ok_or_else(|| invalid("attempt count exhausted"))?;
            self.execute(
                sql::START_JOB,
                QueryParameters::new(&[&attempt, &revision, &target]),
            )?;
            self.execute(
                sql::START_ATTEMPT,
                QueryParameters::new(&[&target, &attempt]),
            )?;
            Ok(json!(Claim {
                target: target.into(),
                entry_id,
                raw: row
                    .snapshot_id
                    .zip(row.record_id)
                    .map(|(snapshot_id, record_id)| RawKey {
                        snapshot_id,
                        record_id
                    }),
                attempt,
                revision
            }))
        })
    }
}
