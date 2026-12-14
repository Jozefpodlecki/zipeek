use crate::contracts::QueryStopReason;
use std::{
    env,
    hash::{DefaultHasher, Hash, Hasher},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

static NEXT_QUERY_ID: AtomicU64 = AtomicU64::new(1);
const SLOW_QUERY: Duration = Duration::from_millis(500);

#[derive(Default)]
pub struct QueryPhases {
    pub prepare: Duration,
    pub plan: Duration,
    pub execute: Duration,
    pub fetch: Duration,
    pub decode: Duration,
    pub chunks: usize,
    pub json_bytes: usize,
}

pub struct QueryTimer {
    started: Instant,
    operation: &'static str,
    id: u64,
    fingerprint: u64,
    trace: bool,
    queue_wait: Option<Duration>,
    phases: Option<QueryPhases>,
    rows: Option<usize>,
    skipped: bool,
    stopped: Option<QueryStopReason>,
}

impl QueryTimer {
    pub fn new(operation: &'static str, sql: &str) -> Self {
        Self::with_queue_wait(operation, sql, None, false)
    }

    pub fn with_queue_wait(
        operation: &'static str,
        sql: &str,
        queue_wait: Option<Duration>,
        profile: bool,
    ) -> Self {
        let started = Instant::now();
        let mut hasher = DefaultHasher::new();
        sql.hash(&mut hasher);
        let fingerprint = hasher.finish();
        let id = NEXT_QUERY_ID.fetch_add(1, Ordering::Relaxed);
        let trace = profile || env::var("ZIPEEK_DUCKDB_QUERY_TRACE").as_deref() == Ok("1");
        if trace {
            eprintln!(
                "DEBUG DuckDB query started operation={operation} query_id={id} fingerprint={fingerprint:016x} queue_ms={:?}",
                queue_wait.map(|duration| duration.as_millis()),
            );
        }
        Self {
            started,
            operation,
            id,
            fingerprint,
            trace,
            queue_wait,
            phases: None,
            rows: None,
            skipped: false,
            stopped: None,
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    pub fn fingerprint(&self) -> u64 {
        self.fingerprint
    }

    pub fn record_phases(&mut self, phases: QueryPhases) {
        self.phases = Some(phases);
    }

    pub fn skip(&mut self) {
        self.skipped = true;
    }

    pub fn stop(&mut self, reason: QueryStopReason) {
        self.stopped = Some(reason);
    }

    pub fn complete(&mut self, rows: usize) {
        self.rows = Some(rows);
    }
}

impl Drop for QueryTimer {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed();
        let slow = elapsed >= SLOW_QUERY
            || self.queue_wait.is_some_and(|duration| duration >= SLOW_QUERY);
        if !slow && !self.trace {
            return;
        }
        let level = if slow { "WARN Slow" } else { "DEBUG" };
        let outcome = if let Some(reason) = self.stopped {
            reason.label()
        } else if self.skipped {
            "execution_skipped"
        } else if self.rows.is_some() {
            "ok"
        } else {
            "failed"
        };
        eprintln!(
            "{level} DuckDB query operation={} query_id={} fingerprint={:016x} elapsed_ms={} queue_ms={:?} returned_rows={:?} outcome={outcome}",
            self.operation,
            self.id,
            self.fingerprint,
            elapsed.as_millis(),
            self.queue_wait.map(|duration| duration.as_millis()),
            self.rows,
        );
        if let Some(phases) = &self.phases {
            eprintln!(
                "{level} DuckDB query phases query_id={} fingerprint={:016x} prepare_us={} planning_us={} execute_us={} fetch_us={} decode_us={} chunks={} json_bytes={}",
                self.id,
                self.fingerprint,
                phases.prepare.as_micros(),
                phases.plan.as_micros(),
                phases.execute.as_micros(),
                phases.fetch.as_micros(),
                phases.decode.as_micros(),
                phases.chunks,
                phases.json_bytes,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Duration, QueryPhases, QueryTimer};

    #[test]
    fn query_identity_distinguishes_invocations_of_the_same_sql() {
        let mut first = QueryTimer::with_queue_wait(
            "native.dictionary.search",
            "SELECT ?",
            Some(Duration::from_millis(20)),
            false,
        );
        let second = QueryTimer::new("native.dictionary.search", "SELECT ?");
        assert_eq!(first.fingerprint(), second.fingerprint());
        assert_ne!(first.id(), second.id());
        assert_eq!(first.queue_wait, Some(Duration::from_millis(20)));
        assert!(second.queue_wait.is_none());
        first.record_phases(QueryPhases {
            execute: Duration::from_millis(10),
            ..QueryPhases::default()
        });
        first.complete(0);
        assert_eq!(first.rows, Some(0));
        assert_eq!(first.phases.as_ref().unwrap().execute.as_millis(), 10);
        assert!(second.rows.is_none());
    }
}
