use super::{
    projection::{RecognitionRow, affected_items, project_rows},
    queries::QueryPlan,
    recording_plan_decoded, schema,
};
use crate::contracts::HistoryRow;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use zipeek_pedagogy::learning::{LearningEvent, LearningItem, RecordingSource};

pub const IMPORT_BATCH_EVENTS: usize = 128;
const INSERT_BATCH_ROWS: usize = 64;
const INSERT_BATCH_PARAMETERS: usize = 512;
const INSERT_BATCH_BYTES: usize = super::payload::MAX_PARAMETER_JSON_BYTES;
// Keep joined result materialization small; unusually dense groups use the existing
// per-item bounded read instead of increasing the browser allocation limit.
pub const RECOGNITION_GROUP_ITEMS: usize = 8;
const RECOGNITION_GROUP_ROWS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulationHostOperation {
    BatchPlanning,
    EventDecoding,
    EventRowConstruction,
    RecognitionIdentityCollection,
    PayloadGrouping,
    ArrowEncoding,
    ArrowBufferCopy,
    RecognitionProjection,
    PreparedPlanning,
}

impl SimulationHostOperation {
    pub const fn label(self) -> &'static str {
        match self {
            Self::BatchPlanning => "Database batch finalization",
            Self::EventDecoding => "Learning event decoding",
            Self::EventRowConstruction => "Learning row construction / serialization",
            Self::RecognitionIdentityCollection => "Recognition identity collection",
            Self::PayloadGrouping => "Learning payload grouping",
            Self::ArrowEncoding => "Arrow IPC encoding",
            Self::ArrowBufferCopy => "Arrow buffer copy",
            Self::RecognitionProjection => "Recognition projection",
            Self::PreparedPlanning => "Prepared fallback planning",
        }
    }
}

/// Browser-only observations; no learner data or engine heap estimate is included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrowFallbackReason {
    Layout,
    Budget { bytes: usize },
    Codec,
}

impl ArrowFallbackReason {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Layout => "Invalid layout",
            Self::Budget { .. } => "IPC budget exceeded",
            Self::Codec => "IPC codec failure",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimulationWorkerEvent {
    HostWork {
        operation: SimulationHostOperation,
        elapsed_ms: u64,
    },
    Opened,
    RecoveryStarted,
    RecoveryCompleted,
    Payload {
        estimated_bytes: usize,
        largest_parameter_bytes: usize,
    },
    ArrowTransfer {
        bytes: usize,
        encoding_ms: Option<u64>,
        ingestion_ms: Option<u64>,
        failed: bool,
    },
    ArrowFallback(ArrowFallbackReason),
    PreparedInserts {
        steps: usize,
    },
    Cleanup {
        elapsed_ms: Option<u64>,
        failed: bool,
    },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SimulationWorkerMetrics {
    pub opened: usize,
    pub recovery_attempts: usize,
    pub recovered_batches: usize,
    pub estimated_payload_bytes: usize,
    pub largest_parameter_bytes: usize,
    pub arrow_transfers: usize,
    pub arrow_bytes: usize,
    pub arrow_failures: usize,
    pub arrow_encoding_ms: u64,
    pub arrow_ingestion_ms: u64,
    pub arrow_fallbacks: usize,
    pub last_arrow_fallback: Option<ArrowFallbackReason>,
    pub prepared_inserts: usize,
    pub cleanup_sessions: usize,
    pub cleanup_failures: usize,
    pub timed_cleanup_sessions: usize,
    pub cleanup_elapsed_ms: u64,
}

impl SimulationWorkerMetrics {
    pub fn observe(&mut self, event: SimulationWorkerEvent) {
        match event {
            SimulationWorkerEvent::HostWork { .. } => {}
            SimulationWorkerEvent::Opened => self.opened += 1,
            SimulationWorkerEvent::RecoveryStarted => self.recovery_attempts += 1,
            SimulationWorkerEvent::RecoveryCompleted => self.recovered_batches += 1,
            SimulationWorkerEvent::Payload {
                estimated_bytes,
                largest_parameter_bytes,
            } => {
                self.estimated_payload_bytes =
                    self.estimated_payload_bytes.saturating_add(estimated_bytes);
                self.largest_parameter_bytes =
                    self.largest_parameter_bytes.max(largest_parameter_bytes);
            }
            SimulationWorkerEvent::ArrowTransfer {
                bytes,
                encoding_ms,
                ingestion_ms,
                failed,
            } => {
                self.arrow_transfers += 1;
                self.arrow_bytes = self.arrow_bytes.saturating_add(bytes);
                self.arrow_encoding_ms = self
                    .arrow_encoding_ms
                    .saturating_add(encoding_ms.unwrap_or(0));
                self.arrow_ingestion_ms = self
                    .arrow_ingestion_ms
                    .saturating_add(ingestion_ms.unwrap_or(0));
                if failed {
                    self.arrow_failures += 1;
                }
            }
            SimulationWorkerEvent::ArrowFallback(reason) => {
                self.arrow_fallbacks += 1;
                self.last_arrow_fallback = Some(reason);
            }
            SimulationWorkerEvent::PreparedInserts { steps } => {
                self.prepared_inserts = self.prepared_inserts.saturating_add(steps);
            }
            SimulationWorkerEvent::Cleanup { elapsed_ms, failed } => {
                self.cleanup_sessions += 1;
                if failed {
                    self.cleanup_failures += 1;
                }
                if let Some(elapsed_ms) = elapsed_ms {
                    self.timed_cleanup_sessions += 1;
                    self.cleanup_elapsed_ms = self.cleanup_elapsed_ms.saturating_add(elapsed_ms);
                }
            }
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum BatchDurability {
    Absent,
    Committed,
    Inconsistent,
}

pub fn batch_durability(expected: usize, matching: usize, missing: usize) -> BatchDurability {
    if expected == 0 {
        return BatchDurability::Inconsistent;
    }
    match (matching, missing) {
        (0, n) if n == expected => BatchDurability::Absent,
        (n, 0) if n == expected => BatchDurability::Committed,
        _ => BatchDurability::Inconsistent,
    }
}

pub fn recognition_group_plan(items: &[(LearningItem, i64)]) -> Result<QueryPlan, String> {
    if items.is_empty() || items.len() > RECOGNITION_GROUP_ITEMS {
        return Err("Invalid Simulator recognition group size".into());
    }
    let parameters = items
        .iter()
        .flat_map(|(item, _)| [json!(item.domain()), json!(item.key())])
        .collect();
    let selected = std::iter::repeat_n("(?, ?)", items.len())
        .collect::<Vec<_>>()
        .join(", ");
    let limit = RECOGNITION_GROUP_ROWS + 1;
    Ok(QueryPlan {
        sql: format!(
            r#"
SELECT o.domain, o.item_id, o.observation_id,
       e.practice_session_id AS event_id,
       a.exercise_id, a.time_json, o.details_json, o.assisted,
       CAST(json_extract(e.evidence_json, '$.recognition_policy') AS VARCHAR) AS policy_json
FROM learning_observations o
JOIN learning_attempts a ON a.attempt_id = o.attempt_id
JOIN learning_events e ON e.event_id = o.event_id
JOIN (VALUES {selected}) AS s(domain, item_id)
    ON s.domain = o.domain AND s.item_id = o.item_id
WHERE o.capability IN ('hanzi_recognition', 'vocabulary_meaning_matching')
ORDER BY o.domain, o.item_id, o.occurred_at_ms, o.observation_id
LIMIT {limit}
"#
        ),
        parameters,
    })
}

#[derive(Deserialize)]
pub struct GroupRecognitionRow {
    domain: String,
    item_id: String,
    #[serde(flatten)]
    evidence: RecognitionRow,
}

pub fn group_projection_values(
    items: &[(LearningItem, i64)],
    rows: Vec<GroupRecognitionRow>,
) -> Result<Option<Vec<Vec<Value>>>, String> {
    if rows.len() > RECOGNITION_GROUP_ROWS {
        return Ok(None);
    }
    let mut grouped = BTreeMap::<(String, String), Vec<RecognitionRow>>::new();
    for row in rows {
        grouped
            .entry((row.domain, row.item_id))
            .or_default()
            .push(row.evidence);
    }
    let mut projections = Vec::with_capacity(items.len());
    for (item, as_of) in items {
        let rows = grouped
            .remove(&(item.domain().to_owned(), item.key()))
            .unwrap_or_default();
        projections.push(project_rows(item, rows, *as_of)?);
    }
    if !grouped.is_empty() {
        return Err("Unexpected recognition group identity".into());
    }
    Ok(Some(projections))
}

pub fn save_recognition_group(rows: &[Vec<Value>]) -> Result<QueryPlan, String> {
    if rows.is_empty()
        || rows.len() > RECOGNITION_GROUP_ITEMS
        || rows.iter().any(|row| row.len() != 10)
    {
        return Err("Invalid Simulator recognition projection group".into());
    }
    let (prefix, rest) = schema::SAVE_RECOGNITION
        .split_once("VALUES")
        .ok_or("Missing recognition values")?;
    let (values, update) = rest
        .split_once("ON CONFLICT")
        .ok_or("Missing recognition upsert")?;
    let placeholders = std::iter::repeat_n(values.trim(), rows.len())
        .collect::<Vec<_>>()
        .join(", ");
    Ok(QueryPlan {
        sql: format!("{prefix}VALUES {placeholders} ON CONFLICT{update}"),
        parameters: rows.iter().flatten().cloned().collect(),
    })
}

fn parameter_bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => text.len().saturating_add(16),
        _ => value.to_string().len().saturating_add(16),
    }
}

fn row_json_bytes(row: &[Value]) -> usize {
    row.iter()
        .map(|value| super::payload::json_value_bytes(value) + 1)
        .sum()
}

#[derive(Default)]
struct InsertGroup {
    parameters: Vec<Value>,
    rows: usize,
    json_bytes: usize,
}

impl InsertGroup {
    fn can_add(&self, width: usize, bytes: usize) -> bool {
        self.rows == 0
            || (self.rows < INSERT_BATCH_ROWS
                && self.parameters.len().saturating_add(width) <= INSERT_BATCH_PARAMETERS
                && self.json_bytes.saturating_add(bytes).saturating_add(2) <= INSERT_BATCH_BYTES)
    }

    fn push(&mut self, row: Vec<Value>, bytes: usize) {
        self.rows += 1;
        self.json_bytes = self.json_bytes.saturating_add(bytes);
        self.parameters.extend(row);
    }
}

#[derive(Default)]
struct TableGroups {
    pending: InsertGroup,
    complete: Vec<InsertGroup>,
}

impl TableGroups {
    fn push(&mut self, row: Vec<Value>) {
        let bytes = row_json_bytes(&row);
        if !self.pending.can_add(row.len(), bytes) {
            self.complete.push(std::mem::take(&mut self.pending));
        }
        self.pending.push(row, bytes);
    }

    fn finish(mut self) -> Vec<InsertGroup> {
        if self.pending.rows != 0 {
            self.complete.push(self.pending);
        }
        self.complete
    }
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

impl BatchInsert {
    pub fn parameter_payload_bytes(&self) -> usize {
        self.parameters.iter().map(parameter_bytes).sum()
    }

    pub fn largest_parameter_bytes(&self) -> usize {
        self.parameters
            .iter()
            .map(parameter_bytes)
            .max()
            .unwrap_or(0)
    }
}

#[derive(Default)]
pub struct SimulationBatchBuilder {
    grouped: BTreeMap<&'static str, TableGroups>,
    affected: BTreeMap<LearningItem, i64>,
    identities: BTreeSet<String>,
}

impl SimulationBatch {
    pub fn prepare(rows: &[HistoryRow]) -> Result<Self, String> {
        if rows.is_empty() || rows.len() > IMPORT_BATCH_EVENTS {
            return Err("Invalid simulation batch size".into());
        }
        let mut builder = SimulationBatchBuilder::default();
        for row in rows {
            builder.push(row)?;
        }
        builder.finish()
    }
}

impl SimulationBatchBuilder {
    pub fn push(&mut self, row: &HistoryRow) -> Result<(), String> {
        self.push_observed(row, || None, |_, _| {})
    }

    pub fn push_observed(
        &mut self,
        row: &HistoryRow,
        mut now: impl FnMut() -> Option<f64>,
        mut observe: impl FnMut(SimulationHostOperation, u64),
    ) -> Result<(), String> {
        if self.identities.len() >= IMPORT_BATCH_EVENTS {
            return Err("Invalid simulation batch size".into());
        }
        if !self.identities.insert(row.session_id.clone()) {
            return Err("Duplicate simulation batch event identity".into());
        }
        let mut started = now();
        let event = LearningEvent::decode(&row.evidence).map_err(|error| error.to_string())?;
        record_plan_span(
            &mut now,
            &mut observe,
            &mut started,
            SimulationHostOperation::EventDecoding,
        );
        if event.source != RecordingSource::Simulator {
            return Err("Bulk simulation import requires simulator evidence".into());
        }
        for item in affected_items(&event) {
            self.affected
                .entry(item)
                .and_modify(|time| *time = (*time).max(event.completed_at.utc_ms))
                .or_insert(event.completed_at.utc_ms);
        }
        record_plan_span(
            &mut now,
            &mut observe,
            &mut started,
            SimulationHostOperation::RecognitionIdentityCollection,
        );
        let statements = recording_plan_decoded(&row.session_id, &row.evidence, &event)
            .map_err(|error| error.to_string())?;
        record_plan_span(
            &mut now,
            &mut observe,
            &mut started,
            SimulationHostOperation::EventRowConstruction,
        );
        for statement in statements {
            self.grouped
                .entry(statement.sql)
                .or_default()
                .push(statement.parameters);
        }
        record_plan_span(
            &mut now,
            &mut observe,
            &mut started,
            SimulationHostOperation::PayloadGrouping,
        );
        Ok(())
    }

    pub fn finish(mut self) -> Result<SimulationBatch, String> {
        if self.identities.is_empty() {
            return Err("Invalid simulation batch size".into());
        }
        let mut inserts = Vec::new();
        for (sql, operation) in [
            (schema::INSERT_EVENT, "Importing simulated events"),
            (schema::INSERT_ATTEMPT, "Importing simulated attempts"),
            (
                schema::INSERT_OBSERVATION,
                "Importing simulated observations",
            ),
            (schema::INSERT_GAME, "Importing simulated games"),
            (schema::INSERT_SET, "Importing simulated study sets"),
        ] {
            let Some(groups) = self.grouped.remove(sql) else {
                continue;
            };
            let (prefix, values) = sql.split_once("VALUES").ok_or("Missing insert values")?;
            for group in groups.finish() {
                let placeholders = std::iter::repeat_n(values.trim(), group.rows)
                    .collect::<Vec<_>>()
                    .join(", ");
                inserts.push(BatchInsert {
                    sql: format!("{prefix}VALUES {placeholders}"),
                    operation,
                    parameters: group.parameters,
                });
            }
        }
        if !self.grouped.is_empty() {
            return Err("Unexpected simulation insert statement".into());
        }
        Ok(SimulationBatch {
            inserts,
            affected: self.affected,
        })
    }
}

fn record_plan_span(
    now: &mut impl FnMut() -> Option<f64>,
    observe: &mut impl FnMut(SimulationHostOperation, u64),
    started: &mut Option<f64>,
    operation: SimulationHostOperation,
) {
    if let Some((start, end)) = (*started).zip(now()) {
        let elapsed = (end - start).max(0.0) as u64;
        if elapsed >= 50 {
            observe(operation, elapsed);
        }
    }
    *started = now();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_metrics_distinguish_opened_sessions_and_recovery_attempts() {
        use SimulationWorkerEvent::*;
        let mut metrics = SimulationWorkerMetrics::default();
        for event in [
            Opened,
            Payload {
                estimated_bytes: 100,
                largest_parameter_bytes: 80,
            },
            RecoveryStarted,
            Opened,
            RecoveryCompleted,
            Payload {
                estimated_bytes: 200,
                largest_parameter_bytes: 60,
            },
        ] {
            metrics.observe(event);
        }
        assert_eq!(
            metrics,
            SimulationWorkerMetrics {
                opened: 2,
                recovery_attempts: 1,
                recovered_batches: 1,
                estimated_payload_bytes: 300,
                largest_parameter_bytes: 80,
                ..SimulationWorkerMetrics::default()
            }
        );
    }

    #[test]
    fn arrow_metrics_distinguish_attempts_fallback_and_prepared_steps() {
        use SimulationWorkerEvent::*;
        let mut metrics = SimulationWorkerMetrics::default();
        metrics.observe(ArrowTransfer {
            bytes: 4096,
            encoding_ms: Some(3),
            ingestion_ms: Some(15),
            failed: false,
        });
        metrics.observe(ArrowTransfer {
            bytes: 2048,
            encoding_ms: Some(2),
            ingestion_ms: None,
            failed: true,
        });
        metrics.observe(ArrowFallback(ArrowFallbackReason::Budget {
            bytes: 4_194_305,
        }));
        metrics.observe(PreparedInserts { steps: 3 });
        assert_eq!(metrics.arrow_transfers, 2);
        assert_eq!(metrics.arrow_bytes, 6144);
        assert_eq!(metrics.arrow_failures, 1);
        assert_eq!(metrics.arrow_encoding_ms, 5);
        assert_eq!(metrics.arrow_ingestion_ms, 15);
        assert_eq!(metrics.arrow_fallbacks, 1);
        assert_eq!(
            metrics.last_arrow_fallback,
            Some(ArrowFallbackReason::Budget { bytes: 4_194_305 })
        );
        assert_eq!(metrics.prepared_inserts, 3);
    }

    #[test]
    fn cleanup_metrics_preserve_missing_timings_and_failed_sessions() {
        let mut metrics = SimulationWorkerMetrics::default();
        for event in [
            SimulationWorkerEvent::Cleanup {
                elapsed_ms: Some(120),
                failed: false,
            },
            SimulationWorkerEvent::Cleanup {
                elapsed_ms: Some(10_000),
                failed: true,
            },
            SimulationWorkerEvent::Cleanup {
                elapsed_ms: None,
                failed: true,
            },
        ] {
            metrics.observe(event);
        }
        assert_eq!(metrics.cleanup_sessions, 3);
        assert_eq!(metrics.cleanup_failures, 2);
        assert_eq!(metrics.timed_cleanup_sessions, 2);
        assert_eq!(metrics.cleanup_elapsed_ms, 10_120);
    }

    #[test]
    fn recovery_requires_all_or_none_of_the_exact_event_markers() {
        assert_eq!(batch_durability(3, 0, 3), BatchDurability::Absent);
        assert_eq!(batch_durability(3, 3, 0), BatchDurability::Committed);
        assert_eq!(batch_durability(3, 1, 2), BatchDurability::Inconsistent);
        assert_eq!(batch_durability(3, 0, 2), BatchDurability::Inconsistent);
        assert_eq!(batch_durability(0, 0, 0), BatchDurability::Inconsistent);
    }

    #[test]
    fn recognition_groups_bind_identities_and_preserve_upsert_shape() {
        let items = [
            (LearningItem::Hanzi('中'), 10),
            (LearningItem::Vocabulary(2), 11),
        ];
        let read = recognition_group_plan(&items).unwrap();
        assert_eq!(
            read.parameters,
            vec![json!("hanzi"), json!("中"), json!("vocabulary"), json!("2")]
        );
        assert!(read.sql.contains("LIMIT 4097"));
        assert_eq!(read.sql.matches('?').count(), 4);
        let write =
            save_recognition_group(&[vec![Value::Null; 10], vec![Value::Null; 10]]).unwrap();
        assert_eq!(write.sql.matches('?').count(), 20);
        assert_eq!(write.sql.matches("ON CONFLICT").count(), 1);
        assert_eq!(write.parameters.len(), 20);
    }

    #[test]
    fn grouped_recognition_keeps_empty_identities_and_falls_back_for_dense_groups() {
        let items = [
            (LearningItem::Hanzi('中'), 10),
            (LearningItem::Vocabulary(2), 11),
        ];
        let projected = group_projection_values(&items, Vec::new())
            .unwrap()
            .unwrap();
        assert_eq!(
            projected,
            items
                .iter()
                .map(|(item, time)| project_rows(item, Vec::new(), *time).unwrap())
                .collect::<Vec<_>>()
        );
        let dense = (0..=RECOGNITION_GROUP_ROWS)
            .map(|_| GroupRecognitionRow {
                domain: "hanzi".into(),
                item_id: "中".into(),
                evidence: RecognitionRow {
                    observation_id: String::new(),
                    event_id: String::new(),
                    exercise_id: String::new(),
                    time_json: String::new(),
                    details_json: String::new(),
                    assisted: false,
                    policy_json: serde_json::to_string(
                        &zipeek_pedagogy::RecognitionPolicy::default(),
                    )
                    .unwrap(),
                },
            })
            .collect();
        assert!(group_projection_values(&items, dense).unwrap().is_none());
    }

    #[test]
    fn bulk_inserts_bound_parameters_without_losing_rows() {
        let rows = vec![vec![Value::Null; 14]; 256];
        let mut groups = TableGroups::default();
        for row in rows.iter().cloned() {
            groups.push(row);
        }
        let chunks = groups.finish();
        assert!(chunks.len() > 1);
        assert_eq!(
            chunks.iter().map(|chunk| chunk.rows).sum::<usize>(),
            rows.len()
        );
        assert!(
            chunks
                .iter()
                .all(|chunk| chunk.parameters.len() <= INSERT_BATCH_PARAMETERS)
        );
    }

    #[test]
    fn large_payloads_are_isolated_without_dropping_them() {
        let rows = vec![
            vec![Value::String("a".repeat(INSERT_BATCH_BYTES + 1))],
            vec![Value::String("b".repeat(INSERT_BATCH_BYTES / 2))],
            vec![Value::String("c".repeat(INSERT_BATCH_BYTES / 2))],
        ];
        let mut groups = TableGroups::default();
        for row in rows.iter().cloned() {
            groups.push(row);
        }
        let groups = groups.finish();
        assert_eq!(
            groups.iter().map(|group| group.rows).collect::<Vec<_>>(),
            vec![1, 1, 1]
        );
        assert_eq!(
            groups
                .into_iter()
                .flat_map(|group| group.parameters)
                .collect::<Vec<_>>(),
            rows.into_iter().flatten().collect::<Vec<_>>()
        );
    }
}
