use super::{projection::affected_items, recording_plan, schema};
use crate::contracts::HistoryRow;
use serde_json::Value;
use std::collections::BTreeMap;
use zipeek_pedagogy::learning::{LearningEvent, LearningItem, RecordingSource};

pub const IMPORT_BATCH_EVENTS: usize = 128;
const INSERT_BATCH_ROWS: usize = 64;
const INSERT_BATCH_PARAMETERS: usize = 512;
const INSERT_BATCH_BYTES: usize = 256 * 1024;

fn parameter_bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => text.len().saturating_add(16),
        _ => value.to_string().len().saturating_add(16),
    }
}

fn insert_chunks(rows: &[Vec<Value>]) -> impl Iterator<Item = &[Vec<Value>]> {
    let mut remaining = rows;
    std::iter::from_fn(move || {
        if remaining.is_empty() {
            return None;
        }
        let mut count = 0;
        let mut parameters = 0_usize;
        let mut bytes = 0_usize;
        for row in remaining.iter().take(INSERT_BATCH_ROWS) {
            let row_bytes = row.iter().map(parameter_bytes).sum::<usize>();
            if count > 0
                && (parameters.saturating_add(row.len()) > INSERT_BATCH_PARAMETERS
                    || bytes.saturating_add(row_bytes) > INSERT_BATCH_BYTES)
            {
                break;
            }
            count += 1;
            parameters = parameters.saturating_add(row.len());
            bytes = bytes.saturating_add(row_bytes);
        }
        let (chunk, rest) = remaining.split_at(count);
        remaining = rest;
        Some(chunk)
    })
}

pub struct SimulationBatch {
    pub inserts: Vec<BatchInsert>,
    pub affected: BTreeMap<LearningItem, i64>,
}

pub struct BatchInsert {
    pub sql: String,
    pub operation: &'static str,
    pub parameters: Vec<Value>,
}

impl SimulationBatch {
    pub fn prepare(rows: &[HistoryRow]) -> Result<Self, String> {
        if rows.is_empty() || rows.len() > IMPORT_BATCH_EVENTS {
            return Err("Invalid simulation batch size".into());
        }
        let mut grouped = BTreeMap::<&str, Vec<Vec<Value>>>::new();
        let mut affected = BTreeMap::<LearningItem, i64>::new();
        for row in rows {
            let event = LearningEvent::decode(&row.evidence).map_err(|error| error.to_string())?;
            if event.source != RecordingSource::Simulator {
                return Err("Bulk simulation import requires simulator evidence".into());
            }
            for item in affected_items(&event) {
                affected
                    .entry(item)
                    .and_modify(|time| *time = (*time).max(event.completed_at.utc_ms))
                    .or_insert(event.completed_at.utc_ms);
            }
            for statement in
                recording_plan(&row.session_id, &row.evidence).map_err(|error| error.to_string())?
            {
                grouped
                    .entry(statement.sql)
                    .or_default()
                    .push(statement.parameters);
            }
        }
        let mut inserts = Vec::new();
        for (sql, operation) in [
            (schema::INSERT_EVENT, "Importing simulated events"),
            (schema::INSERT_ATTEMPT, "Importing simulated attempts"),
            (schema::INSERT_OBSERVATION, "Importing simulated observations"),
            (schema::INSERT_GAME, "Importing simulated games"),
            (schema::INSERT_SET, "Importing simulated study sets"),
        ] {
            let Some(rows) = grouped.remove(sql) else {
                continue;
            };
            let (prefix, values) = sql.split_once("VALUES").ok_or("Missing insert values")?;
            for chunk in insert_chunks(&rows) {
                let placeholders = std::iter::repeat_n(values.trim(), chunk.len())
                    .collect::<Vec<_>>()
                    .join(", ");
                inserts.push(BatchInsert {
                    sql: format!("{prefix}VALUES {placeholders}"),
                    operation,
                    parameters: chunk.iter().flatten().cloned().collect(),
                });
            }
        }
        if !grouped.is_empty() {
            return Err("Unexpected simulation insert statement".into());
        }
        Ok(Self { inserts, affected })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bulk_inserts_bound_parameters_without_losing_rows() {
        let rows = vec![vec![Value::Null; 14]; 256];
        let chunks = insert_chunks(&rows).collect::<Vec<_>>();
        assert!(chunks.len() > 1);
        assert_eq!(
            chunks.iter().map(|chunk| chunk.len()).sum::<usize>(),
            rows.len()
        );
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.len() * 14 <= INSERT_BATCH_PARAMETERS)
        );
    }

    #[test]
    fn large_payloads_are_isolated_without_dropping_them() {
        let rows = vec![
            vec![Value::String("a".repeat(INSERT_BATCH_BYTES + 1))],
            vec![Value::String("b".repeat(INSERT_BATCH_BYTES / 2))],
            vec![Value::String("c".repeat(INSERT_BATCH_BYTES / 2))],
        ];
        assert_eq!(
            insert_chunks(&rows)
                .map(|chunk| chunk.len())
                .collect::<Vec<_>>(),
            vec![1, 1, 1]
        );
    }
}
