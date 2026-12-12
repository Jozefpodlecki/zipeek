use std::env;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    time::{Duration, Instant},
};

pub struct QueryTimer {
    started: Instant,
    operation: &'static str,
    fingerprint: u64,
    rows: Option<usize>,
}

impl QueryTimer {
    pub fn new(operation: &'static str, sql: &str) -> Self {
        let mut hasher = DefaultHasher::new();
        sql.hash(&mut hasher);
        let fingerprint = hasher.finish();
        if env::var("ZIPEEK_DUCKDB_QUERY_TRACE").as_deref() == Ok("1") {
            eprintln!(
                "DEBUG DuckDB query started operation={operation} fingerprint={fingerprint:016x}"
            );
        }
        Self {
            started: Instant::now(),
            operation,
            fingerprint,
            rows: None,
        }
    }

    pub fn complete(&mut self, rows: usize) {
        self.rows = Some(rows);
    }
}

impl Drop for QueryTimer {
    fn drop(&mut self) {
        let elapsed = self.started.elapsed();
        if elapsed >= Duration::from_millis(500) {
            eprintln!(
                "WARN Slow DuckDB query operation={} fingerprint={:016x} elapsed_ms={} returned_rows={:?}",
                self.operation,
                self.fingerprint,
                elapsed.as_millis(),
                self.rows,
            );
        }
    }
}
