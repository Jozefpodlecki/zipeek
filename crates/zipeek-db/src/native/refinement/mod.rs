use super::{Connection, DatabaseSession, Parameters, QueryParameter, TransactionFailure};
use crate::refinement::QueueStatus;
use crate::refinement::{Claim, JobOutcome, RefinementError, RefinementHistory, RefinementRequest, SOURCE_MUTATION_BLOCKED_REASON};
use serde_json::{Value, json};

mod mutation;
mod queries;
#[cfg(test)]
mod tests;

impl From<super::Error> for RefinementError {
    fn from(error: super::Error) -> Self {
        Self::Database(error.to_string())
    }
}

fn invalid(error: impl ToString) -> RefinementError {
    RefinementError::Invalid(error.to_string())
}

fn rows(
    connection: &Connection,
    sql: &str,
    parameters: &[&dyn QueryParameter],
) -> Result<Vec<Value>, RefinementError> {
    let query = format!("SELECT to_json(result)::VARCHAR FROM ({sql}) AS result");
    let mut result = connection.query(&query, Parameters::Positional(parameters))?;
    let mut rows = Vec::new();
    while let Some(chunk) = result.next_chunk()? {
        let vector = chunk.get_vector_at::<String>(0)?;
        let reader = vector.reader()?;
        for value in reader.iter() {
            rows.push(
                serde_json::from_str(value.ok_or_else(|| invalid("null refinement result"))?)
                    .map_err(invalid)?,
            );
            if rows.len() > 256 {
                return Err(invalid("refinement result exceeds its bound"));
            }
        }
    }
    Ok(rows)
}

fn execute(
    connection: &Connection,
    sql: &str,
    parameters: &[&dyn QueryParameter],
) -> Result<(), RefinementError> {
    connection
        .prepare(sql, false)?
        .execute(Parameters::Positional(parameters))?
        .drain()?;
    Ok(())
}

fn one(
    connection: &Connection,
    sql: &str,
    parameters: &[&dyn QueryParameter],
) -> Result<Value, RefinementError> {
    rows(connection, sql, parameters)?
        .into_iter()
        .next()
        .ok_or(RefinementError::Conflict)
}

fn transaction<T>(
    connection: &Connection,
    operation: impl FnOnce() -> Result<T, RefinementError>,
) -> Result<T, RefinementError> {
    DatabaseSession::new(connection)
        .with_transaction(|_| operation())
        .map_err(|error| match error {
            TransactionFailure::Operation(error) => error,
            error => RefinementError::Database(error.to_string()),
        })
}

fn claim_matches(connection: &Connection, claim: &Claim) -> Result<(), RefinementError> {
    let row = one(
        connection,
        "SELECT entry_id, revision FROM lexical_refinement_jobs WHERE target = $1 AND attempts = $2 AND state = 'running'",
        &[&claim.target, &claim.attempt],
    )?;
    if row["entry_id"].as_u64() != claim.entry_id.map(u64::from)
        || row["revision"].as_u64() != Some(claim.revision)
    {
        return Err(RefinementError::Conflict);
    }
    Ok(())
}

fn prepared(connection: &Connection) -> Result<bool, RefinementError> {
    Ok(one(connection,"SELECT count(*) AS count FROM information_schema.tables WHERE table_schema = 'main' AND table_catalog = current_database() AND table_name = 'lexical_refinement_jobs'",&[])?["count"].as_u64() == Some(1))
}

fn prepare(connection: &Connection) -> Result<(), RefinementError> {
    transaction(connection, || {
        for statement in include_str!("schema.sql")
            .split(';')
            .map(str::trim)
            .filter(|statement| !statement.is_empty())
        {
            connection.execute(statement, Parameters::None)?;
        }
        execute(
            connection,
            "INSERT INTO lexical_revisions (entry_id, revision) SELECT id, 0 FROM lexical_entries ON CONFLICT DO NOTHING",
            &[],
        )?;
        execute(
            connection,
            "INSERT INTO lexical_refinement_jobs (target,entry_id,state,priority) SELECT 'entry:' || id::VARCHAR, id, 'pending', CASE WHEN hsk2_level IS NOT NULL OR hsk3_level IS NOT NULL THEN 10 ELSE 0 END FROM lexical_entries WHERE review_status = 'pending' AND id NOT IN (SELECT entry_id FROM lexical_authored_entries) ON CONFLICT DO NOTHING",
            &[],
        )?;
        execute(
            connection,
            "INSERT INTO lexical_refinement_jobs (target,snapshot_id,record_id,state,priority,error) SELECT 'source:' || snapshot_id::VARCHAR || ':' || record_id::VARCHAR, snapshot_id, record_id, 'blocked', 0, $1 FROM lexical_source_resolutions WHERE entry_id IS NULL AND status <> 'invalid' ON CONFLICT DO NOTHING",
            &[&SOURCE_MUTATION_BLOCKED_REASON],
        )
    })
}

pub fn initialize(connection: &Connection) -> Result<(), RefinementError> {
    if !prepared(connection)? {
        prepare(connection)?;
    }
    transaction(connection, || {
        execute(
            connection,
            "UPDATE lexical_refinement_attempts SET state = 'interrupted', finished_at = current_timestamp WHERE state = 'running'",
            &[],
        )?;
        execute(
            connection,
            "UPDATE lexical_refinement_jobs SET state = 'blocked', error = $1, retry_at = NULL, updated_at = current_timestamp WHERE entry_id IS NULL AND state IN ('pending','running','retry_scheduled','deferred')",
            &[&SOURCE_MUTATION_BLOCKED_REASON],
        )?;
        execute(
            connection,
            "UPDATE lexical_refinement_jobs SET state = 'retry_scheduled', retry_limit = greatest(retry_limit + 1, attempts + 1), retry_at = current_timestamp, error = 'Interrupted application session', updated_at = current_timestamp WHERE entry_id IS NOT NULL AND state = 'running'",
            &[],
        )?;
        Ok(())
    })
}

pub fn handle(
    connection: &Connection,
    request: RefinementRequest,
) -> Result<Value, RefinementError> {
    match request {
        RefinementRequest::Initialize => {
            initialize(connection)?;
            Ok(json!({"initialized":true}))
        }
        RefinementRequest::Prepare => {
            if !prepared(connection)? {
                prepare(connection)?;
            }
            Ok(Value::Null)
        }
        RefinementRequest::Status => {
            if prepared(connection)? {
                queries::status(connection)
            } else {
                Ok(serde_json::to_value(QueueStatus {
                    available: true,
                    ..Default::default()
                })
                .map_err(invalid)?)
            }
        }
        RefinementRequest::Claim { max_attempts } => claim(connection, max_attempts),
        RefinementRequest::Entry { entry_id } => queries::entry(connection, entry_id),
        RefinementRequest::Raw { key } => one(
            connection,
            "SELECT r.*, s.filename, s.attribution, s.license, s.sha256 AS source_sha256 FROM lexical_raw_records AS r JOIN lexical_source_snapshots AS s ON s.id = r.snapshot_id WHERE r.snapshot_id = $1 AND r.record_id = $2",
            &[&key.snapshot_id, &key.record_id],
        ),
        RefinementRequest::Search { query } => Ok(json!(rows(
            connection,
            "SELECT id, simplified, traditional, pinyin_numeric, kind FROM lexical_entries WHERE simplified = $1 OR traditional = $1 ORDER BY id LIMIT 12",
            &[&query]
        )?)),
        RefinementRequest::Categories { query } => Ok(json!(rows(
            connection,
            "SELECT c.id,c.slug,c.label,c.description,c.parent_id,p.label AS parent_label FROM categories AS c LEFT JOIN categories AS p ON p.id = c.parent_id WHERE c.status = 'active' AND (contains(lower(c.label),lower($1)) OR contains(lower(c.slug),lower($1)) OR contains(lower(c.description),lower($1))) ORDER BY CASE WHEN lower(c.label) = lower($1) OR lower(c.slug) = lower($1) THEN 0 WHEN contains(lower(c.label),lower($1)) THEN 1 ELSE 2 END,c.id LIMIT 12",
            &[&query]
        )?)),
        RefinementRequest::Grammar { query } => Ok(json!(rows(
            connection,
            "SELECT id,label,explanation FROM grammar_patterns WHERE contains(lower(label),lower($1)) OR contains(lower(explanation),lower($1)) ORDER BY id LIMIT 8",
            &[&query]
        )?)),
        RefinementRequest::History { request } => {
            if prepared(connection)? {
                queries::history(connection, request)
            } else {
                serde_json::to_value(RefinementHistory::default()).map_err(invalid)
            }
        }
        RefinementRequest::Commit {
            claim,
            changes,
            attribution,
            latency_ms,
        } => mutation::commit(connection, &claim, changes, attribution, latency_ms),
        RefinementRequest::Finish {
            claim,
            state,
            error,
            retry_after_ms,
            latency_ms,
        } => transaction(connection, || {
            claim_matches(connection, &claim)?;
            let interrupted = matches!(state, JobOutcome::Interrupted);
            let attempt_state = state.code();
            let state = if interrupted {
                "pending"
            } else {
                attempt_state
            };
            if interrupted {
                execute(
                    connection,
                    "UPDATE lexical_refinement_jobs SET retry_limit = greatest(retry_limit + 1, attempts + 1) WHERE target = $1",
                    &[&claim.target],
                )?;
            }
            let error = error
                .as_deref()
                .map(|error| error.chars().take(1024).collect::<String>());
            let delay = retry_after_ms.min(300_000) as i64;
            execute(
                connection,
                "UPDATE lexical_refinement_jobs SET state = $1, error = $2, retry_at = current_timestamp + $3 * INTERVAL '1 millisecond', updated_at = current_timestamp, finished_at = current_timestamp WHERE target = $4",
                &[&state, &error, &delay, &claim.target],
            )?;
            execute(
                connection,
                "UPDATE lexical_refinement_attempts SET state = $1, error = $2, latency_ms = $3, finished_at = current_timestamp WHERE target = $4 AND attempt = $5",
                &[
                    &attempt_state,
                    &error,
                    &latency_ms,
                    &claim.target,
                    &claim.attempt,
                ],
            )?;
            Ok(json!({"state":state}))
        }),
        RefinementRequest::Event {
            claim,
            stage,
            payload,
        } => {
            claim_matches(connection, &claim)?;
            let payload: String = payload.chars().take(8192).collect();
            let stage: String = stage.chars().take(64).collect();
            execute(
                connection,
                "INSERT INTO lexical_refinement_events (target,attempt,stage,payload) VALUES ($1,$2,$3,$4)",
                &[&claim.target, &claim.attempt, &stage, &payload],
            )?;
            execute(
                connection,
                "UPDATE lexical_refinement_jobs SET updated_at = current_timestamp WHERE target = $1",
                &[&claim.target],
            )?;
            execute(
                connection,
                "DELETE FROM lexical_refinement_events WHERE id < (SELECT CASE WHEN max(id) > 10000 THEN max(id) - 10000 ELSE 0 END FROM lexical_refinement_events)",
                &[],
            )?;
            Ok(json!({"recorded":true}))
        }
        RefinementRequest::Retry { target } => {
            execute(
                connection,
                "UPDATE lexical_refinement_jobs SET state = 'pending', retry_limit = attempts + 3, retry_at = NULL, error = NULL, updated_at = current_timestamp WHERE entry_id IS NOT NULL AND ($1 IS NULL OR target = $1) AND state IN ('failed','deferred','cancelled','stale')",
                &[&target],
            )?;
            Ok(json!({"retry_requested":true}))
        }
        RefinementRequest::Enqueue { entry_id, priority } => {
            let entry = one(
                connection,
                "SELECT review_status FROM lexical_entries WHERE id = $1",
                &[&entry_id],
            )?;
            if entry["review_status"] != "pending"
                || !rows(
                    connection,
                    "SELECT entry_id FROM lexical_authored_entries WHERE entry_id = $1",
                    &[&entry_id],
                )?
                .is_empty()
            {
                return Err(RefinementError::Protected);
            }
            let target = format!("entry:{entry_id}");
            execute(
                connection,
                "INSERT INTO lexical_refinement_jobs (target,entry_id,state,priority) VALUES ($1,$2,'pending',$3) ON CONFLICT (target) DO UPDATE SET state = CASE WHEN lexical_refinement_jobs.state = 'running' THEN 'running' ELSE 'pending' END, retry_limit = lexical_refinement_jobs.attempts + 3, priority = excluded.priority, retry_at = NULL, error = NULL, updated_at = current_timestamp",
                &[&target, &entry_id, &priority],
            )?;
            Ok(json!({"target":target}))
        }
        RefinementRequest::Priority { target, priority } => {
            execute(
                connection,
                "UPDATE lexical_refinement_jobs SET priority = $1 WHERE target = $2",
                &[&priority, &target],
            )?;
            Ok(json!({"priority":priority}))
        }
        RefinementRequest::Revert { change_id } => mutation::revert(connection, change_id),
    }
}

fn claim(connection: &Connection, max_attempts: u32) -> Result<Value, RefinementError> {
    if !(1..=10).contains(&max_attempts) {
        return Err(invalid("attempt budget must be 1 to 10"));
    }
    transaction(connection, || {
        execute(
            connection,
            "UPDATE lexical_refinement_jobs SET state = 'failed', error = 'Attempt budget exhausted' WHERE entry_id IS NOT NULL AND state IN ('pending','retry_scheduled') AND attempts >= greatest(retry_limit,$1)",
            &[&max_attempts],
        )?;
        let candidates = rows(
            connection,
            "SELECT target,entry_id,snapshot_id,record_id,attempts FROM lexical_refinement_jobs WHERE entry_id IS NOT NULL AND state IN ('pending','retry_scheduled') AND attempts < greatest(retry_limit,$1) AND (retry_at IS NULL OR retry_at <= current_timestamp) ORDER BY priority DESC, target LIMIT 1",
            &[&max_attempts],
        )?;
        let Some(row) = candidates.first() else {
            return Ok(Value::Null);
        };
        let target = row["target"]
            .as_str()
            .ok_or_else(|| invalid("invalid job target"))?;
        let entry_id = row["entry_id"].as_u64().map(|id| id as u32);
        let revision = if let Some(id) = entry_id {
            one(
                connection,
                "SELECT revision FROM lexical_revisions WHERE entry_id = $1",
                &[&id],
            )?["revision"]
                .as_u64()
                .ok_or_else(|| invalid("missing entry revision"))?
        } else {
            0
        };
        let attempt = row["attempts"]
            .as_u64()
            .ok_or_else(|| invalid("invalid attempt count"))? as u32
            + 1;
        execute(
            connection,
            "UPDATE lexical_refinement_jobs SET state = 'running', attempts = $1, revision = $2, started_at = current_timestamp, updated_at = current_timestamp, error = NULL WHERE target = $3",
            &[&attempt, &revision, &target],
        )?;
        execute(
            connection,
            "INSERT INTO lexical_refinement_attempts (target,attempt,state) VALUES ($1,$2,'running')",
            &[&target, &attempt],
        )?;
        Ok(json!(Claim {
            target: target.into(),
            entry_id,
            raw: row["snapshot_id"]
                .as_u64()
                .zip(row["record_id"].as_u64())
                .map(|(snapshot_id, record_id)| crate::refinement::RawKey {
                    snapshot_id: snapshot_id as u32,
                    record_id: record_id as u32
                }),
            attempt,
            revision
        }))
    })
}
