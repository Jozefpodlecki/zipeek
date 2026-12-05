use super::{projection::affected_items, recording_plan, schema};
use crate::contracts::HistoryRow;
use serde_json::Value;
use std::collections::BTreeMap;
use zipeek_pedagogy::learning::{LearningEvent, LearningItem, RecordingSource};

pub const IMPORT_BATCH_EVENTS: usize = 128;
const INSERT_BATCH_ROWS: usize = 256;

pub struct SimulationBatch {
    pub inserts: Vec<BatchInsert>,
    pub affected: BTreeMap<LearningItem, i64>,
}

pub struct BatchInsert {
    pub sql: String,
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
        for sql in [
            schema::INSERT_EVENT,
            schema::INSERT_ATTEMPT,
            schema::INSERT_OBSERVATION,
            schema::INSERT_GAME,
            schema::INSERT_SET,
        ] {
            let Some(rows) = grouped.remove(sql) else {
                continue;
            };
            let (prefix, values) = sql.split_once("VALUES").ok_or("Missing insert values")?;
            for chunk in rows.chunks(INSERT_BATCH_ROWS) {
                let placeholders = std::iter::repeat_n(values.trim(), chunk.len())
                    .collect::<Vec<_>>()
                    .join(", ");
                inserts.push(BatchInsert {
                    sql: format!("{prefix}VALUES {placeholders}"),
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
