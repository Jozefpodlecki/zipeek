use crate::native::*;
use crate::refinement::*;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use zipeek_data_protocol::LexicalEntryId;

use super::{NativeRefinementError, error::invalid, sql};

#[derive(Deserialize)]
struct RunningClaim {
    capability: RefinementCapability,
    entry_id: Option<u32>,
    sense_id: Option<u32>,
    snapshot_id: Option<u32>,
    record_id: Option<u32>,
    revision: u64,
}

#[derive(Deserialize)]
struct CountRow {
    count: u64,
}

#[derive(Deserialize)]
struct ClaimCandidate {
    target: String,
    capability: RefinementCapability,
    entry_id: Option<u32>,
    sense_id: Option<u32>,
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
        let (entry_id, sense_id) = claim.target_identity.entry_sense_ids().ok_or(NativeRefinementError::Conflict)?;
        if !claim.capability.implemented()
            || claim.target_identity.key(claim.capability).as_deref() != Some(claim.target.as_str())
        {
            return Err(NativeRefinementError::Conflict);
        }
        let row: RunningClaim = self.read_one(
            sql::RUNNING_CLAIM,
            QueryParameters::new(&[&claim.target, &claim.attempt]),
        )?;
        if row.capability != claim.capability
            || row.entry_id != Some(entry_id)
            || row.sense_id != sense_id
            || row.snapshot_id.is_some()
            || row.record_id.is_some()
            || row.revision != claim.revision
        {
            return Err(NativeRefinementError::Conflict);
        }
        Ok(())
    }

    fn prepared(&self) -> Result<bool, NativeRefinementError> {
        let row: CountRow = self.read_one(sql::PREPARED, QueryParameters::EMPTY)?;
        Ok(row.count > 0)
    }

    fn validate_refinement_schema(&self) -> Result<(), NativeRefinementError> {
        let row: CountRow = self.read_one(sql::REFINEMENT_SCHEMA, QueryParameters::EMPTY)?;
        if row.count != 1 {
            return Err(invalid(
                "Refinement schema does not match the current development contract; regenerate and install the dictionary",
            ));
        }
        let registry: CountRow = self.read_one(sql::REFINEMENT_REGISTRY, QueryParameters::EMPTY)?;
        if registry.count != 1 {
            return Err(invalid(
                "Refinement capability registry does not match the current development contract; regenerate and install the dictionary",
            ));
        }
        Ok(())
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
            self.validate_refinement_schema()?;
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
        self.validate_refinement_schema()?;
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
                self.validate_refinement_schema()?;
                Ok(Value::Null)
            }
            RefinementRequest::PrepareDifficulty => {
                self.prepare_difficulty()?;
                Ok(Value::Null)
            }
            RefinementRequest::PrepareVisual => {
                self.prepare_visual()?;
                Ok(Value::Null)
            }
            RefinementRequest::VisualResearch { claim } => Ok(serde_json::to_value(self.visual_claim_research(&claim)?)?),
            RefinementRequest::CommitVisual { claim, input_sha256, draft, attribution, latency_ms } =>
                self.commit_visual_job(&claim, &input_sha256, draft, attribution, latency_ms),
            RefinementRequest::DifficultyResearch { claim } => Ok(serde_json::to_value(self.difficulty_research(&claim)?)?),
            RefinementRequest::CommitDifficulty { claim, input_sha256, drafts, attribution, latency_ms } => {
                self.commit_difficulty(&claim, &input_sha256, drafts, attribution, latency_ms)
            }
            RefinementRequest::Status => {
                if self.prepared()? {
                    self.validate_refinement_schema()?;
                    self.status()
                } else {
                    Ok(serde_json::to_value(QueueStatus {
                        available: true,
                        ..Default::default()
                    })?)
                }
            }
            RefinementRequest::Claim {
                capability,
                max_attempts,
            } => self.claim(capability, max_attempts),
            RefinementRequest::ClaimEntry {
                capability,
                max_attempts,
                entry_id,
            } => self.claim_selected(capability, max_attempts, Some(entry_id)),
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
                    self.validate_refinement_schema()?;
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
                decision,
                error,
                retry_after_ms,
                latency_ms,
            } => self.transaction(|| {
                self.claim_matches(&claim)?;
                let retained_difficulty = claim.capability == RefinementCapability::Difficulty
                    && matches!(state, JobOutcome::Completed) && decision.is_none();
                let retained_visual = claim.capability == RefinementCapability::VisualRepresentation
                    && matches!(state, JobOutcome::Completed) && decision.is_none();
                if retained_visual {
                    let research = self.visual_claim_research_in_transaction(&claim)?;
                    if research.revision != claim.revision || !research.existing.is_some_and(|assessment| assessment.input_current) {
                        return Err(NativeRefinementError::Conflict);
                    }
                }
                if retained_difficulty {
                    self.confirm_current_difficulty(&claim)?;
                } else if !retained_visual {
                    match (state, decision.as_ref().map(|decision| decision.outcome)) {
                        (JobOutcome::Completed, Some(RefinementOutcome::Unchanged))
                        | (JobOutcome::Deferred, Some(RefinementOutcome::Deferred))
                            if claim.capability == RefinementCapability::Lexical => {}
                        (JobOutcome::Completed, _) | (_, Some(_)) => {
                            return Err(invalid("invalid semantic refinement settlement"));
                        }
                        _ => {}
                    }
                }
                let outcome = if retained_difficulty || retained_visual {
                    Some(RefinementOutcome::Unchanged.code())
                } else {
                    decision.as_ref().map(|decision| decision.outcome.code())
                };
                let rationale = if retained_difficulty {
                    Some("Current fingerprint-bound difficulty assessment retained.")
                } else {
                    decision.as_ref().map(|decision| decision.rationale.as_str())
                };
                let attribution = decision.as_ref().map(|decision| &decision.attribution);
                let provider = attribution.map(|value| value.provider.as_str());
                let model = attribution.map(|value| value.model.as_str());
                let reasoning = attribution.and_then(|value| value.reasoning.as_deref());
                let contract = attribution.map(|value| value.contract.as_str());
                let state = if matches!(state, JobOutcome::RetryScheduled) {
                    let budget = self.one(
                        "SELECT retry_limit FROM refinement_jobs WHERE target = $1",
                        QueryParameters::new(&[&claim.target]),
                    )?;
                    let limit = budget["retry_limit"]
                        .as_u64()
                        .ok_or_else(|| invalid("invalid retry budget"))?;
                    if u64::from(claim.attempt) >= limit {
                        JobOutcome::Failed
                    } else {
                        state
                    }
                } else {
                    state
                };
                let settled = state;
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
                        &outcome,
                        &rationale,
                        &provider,
                        &model,
                        &reasoning,
                        &contract,
                    ]),
                )?;
                Ok(json!(settled))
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
            RefinementRequest::Retry {
                capability,
                target,
            } => {
                if !capability.implemented()
                    || target.as_ref().is_some_and(|key| {
                        RefinementCapability::for_key(key) != Some(capability)
                    })
                {
                    return Err(invalid("invalid refinement retry capability"));
                }
                let capability_code = capability.code();
                self.execute(sql::RETRY_JOBS, QueryParameters::new(&[&target, &capability_code]))?;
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
                let entry_id = LexicalEntryId::new(entry_id).map_err(invalid)?;
                let target = RefinementTarget::Entry { entry_id }
                    .key(RefinementCapability::Lexical)
                    .ok_or_else(|| invalid("invalid lexical target"))?;
                let entry_id = entry_id.get();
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

    pub(super) fn claim(
        &self,
        capability: RefinementCapability,
        max_attempts: u32,
    ) -> Result<Value, NativeRefinementError> {
        self.claim_selected(capability, max_attempts, None)
    }

    fn claim_selected(
        &self,
        capability: RefinementCapability,
        max_attempts: u32,
        entry_id: Option<u32>,
    ) -> Result<Value, NativeRefinementError> {
        if !capability.implemented() {
            return Err(invalid("refinement capability is not implemented"));
        }
        let capability_code = capability.code();
        if !(1..=10).contains(&max_attempts) {
            return Err(invalid("attempt budget must be 1 to 10"));
        }
        self.transaction(|| {
            match entry_id {
                Some(id) => self.execute(
                    sql::EXHAUST_ENTRY_JOB,
                    QueryParameters::new(&[&max_attempts, &id, &capability_code]),
                )?,
                None => self.execute(
                    sql::EXHAUST_JOBS,
                    QueryParameters::new(&[&max_attempts, &capability_code]),
                )?,
            }
            let candidates: Vec<ClaimCandidate> = match entry_id {
                Some(id) => self.read(
                    sql::CLAIM_ENTRY_CANDIDATE,
                    QueryParameters::new(&[&max_attempts, &id, &capability_code]),
                )?,
                None => self.read(
                    sql::CLAIM_CANDIDATE,
                    QueryParameters::new(&[&max_attempts, &capability_code]),
                )?,
            };
            let Some(row) = candidates.first() else {
                return Ok(Value::Null);
            };
            let target = row.target.as_str();
            let (target_capability, target_identity) = RefinementTarget::parse_key(target)
                .ok_or_else(|| invalid("invalid claimed target identity"))?;
            let (id, sense_id) = target_identity.entry_sense_ids()
                .ok_or_else(|| invalid("source targets cannot be claimed"))?;
            if target_capability != capability || row.capability != capability
                || row.entry_id != Some(id) || row.sense_id != sense_id
                || row.snapshot_id.is_some() || row.record_id.is_some()
            {
                return Err(invalid("invalid persisted refinement target"));
            }
            let revision = self
                .read_one::<RevisionRow>(sql::ENTRY_REVISION, QueryParameters::new(&[&id]))?
                .revision;
            let attempt = row
                .attempts
                .checked_add(1)
                .ok_or_else(|| invalid("attempt count exhausted"))?;
            self.execute(
                sql::START_JOB,
                QueryParameters::new(&[&attempt, &revision, &target, &max_attempts]),
            )?;
            self.execute(
                sql::START_ATTEMPT,
                QueryParameters::new(&[&target, &attempt]),
            )?;
            Ok(json!(Claim {
                capability,
                target: target.into(),
                target_identity,
                attempt,
                revision
            }))
        })
    }
}
