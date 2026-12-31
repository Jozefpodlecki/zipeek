use serde_json::{Value, json};
use zipeek_pedagogy::learning::MAX_TIMESTAMP_MS;

use super::{RecordingStatement, queries::QueryPlan};

pub const LAST_RUN: &str =
    "SELECT CAST(last_run_ms AS VARCHAR) AS last_run_ms FROM learning_retention_state WHERE active";
pub const SAVE_RUN: &str = "INSERT INTO learning_retention_state VALUES (true, ?) ON CONFLICT (active) DO UPDATE SET last_run_ms = excluded.last_run_ms";

#[derive(Clone, Copy, Debug)]
pub struct HistoryPruneRequest {
    pub now_ms: i64,
    pub minimum_age_ms: i64,
    pub interval_ms: i64,
    pub batch_size: u16,
}

impl HistoryPruneRequest {
    pub fn validate(self) -> Result<(), String> {
        if !(1..=MAX_TIMESTAMP_MS).contains(&self.now_ms)
            || !(1..=MAX_TIMESTAMP_MS).contains(&self.minimum_age_ms)
            || !(60_000..=86_400_000).contains(&self.interval_ms)
            || !(1..=100).contains(&self.batch_size)
        {
            return Err("Invalid history cleanup request".into());
        }
        Ok(())
    }

    pub fn due(self, rows: &[Value]) -> Result<bool, String> {
        self.validate()?;
        match rows {
            [] => Ok(true),
            [row] => {
                let previous = row["last_run_ms"]
                    .as_str()
                    .and_then(|value| value.parse::<i64>().ok())
                    .filter(|value| (0..=MAX_TIMESTAMP_MS).contains(value))
                    .ok_or("Invalid history cleanup schedule")?;
                Ok(self.now_ms.saturating_sub(previous) >= self.interval_ms)
            }
            _ => Err("Invalid history cleanup schedule".into()),
        }
    }

    pub fn candidates(self) -> Result<QueryPlan, String> {
        self.validate()?;
        Ok(QueryPlan {
            sql: "SELECT event_id, evidence_json AS evidence FROM learning_events WHERE source = 'learner' AND kind IN ('practice', 'game') AND completed_at_ms < ? ORDER BY completed_at_ms, event_id LIMIT ?".into(),
            parameters: vec![json!(self.now_ms.saturating_sub(self.minimum_age_ms)), json!(self.batch_size)],
        })
    }
}

pub fn delete_event(id: &str) -> Vec<RecordingStatement> {
    [
        "DELETE FROM learning_observations WHERE event_id = ?",
        "DELETE FROM learning_attempts WHERE event_id = ?",
        "DELETE FROM learning_games WHERE event_id = ?",
        "DELETE FROM learning_events WHERE event_id = ?",
    ]
    .into_iter()
    .map(|sql| RecordingStatement {
        sql,
        parameters: vec![json!(id)],
    })
    .collect()
}
