use js_sys::{Array, JSON};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::Value;
use wasm_bindgen::JsValue;
use zipeek_pedagogy::learning::{LearningEvent, analysis::ANALYSIS_BATCH_ITEMS};

use crate::PracticeOutcomeSummary;
use crate::learning::{
    analysis::{AnalysisCheckpoint, checkpoint_plan, source_revision_plan},
    material_progress::{self, MaterialProgressRefresh},
    projection::{affected_items, project_rows},
    queries::LearningQuery,
    recording_plan, schema,
};
use crate::word_sets::{self, READ_MEMBERS, READ_SETS, READ_STATE, ReplaceWordSets, UserWordSet};

use super::super::{
    DbError, duckdb_api::DbConnection, error::js_error, personal_storage::PersonalDatabase,
};
use super::{
    HistoryLock, HistoryRows, PersonalHistoryError, SnapshotError, snapshot::read_snapshot_bytes,
};

#[derive(Deserialize)]
struct StoredEvidence {
    evidence: String,
}

#[derive(Clone)]
pub struct PersonalLearningHistory {
    database: PersonalDatabase,
    lock: HistoryLock,
}

impl PersonalLearningHistory {
    pub fn new(database: PersonalDatabase) -> Self {
        Self {
            lock: HistoryLock::new(database.clone()),
            database,
        }
    }

    pub async fn query(&self, query: LearningQuery) -> Result<Vec<Value>, DbError> {
        let plan = query.plan().map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let params = parameters(&plan.parameters)?;
                    let rows = session
                        .connection()
                        .execute_prepared(&plan.sql, &params, "Querying learning data")
                        .await?;
                    decode_rows(rows)
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn refresh_material_progress(
        &self,
        refresh: MaterialProgressRefresh,
    ) -> Result<bool, DbError> {
        let statements = refresh
            .statements()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let raw = transaction
                            .connection()
                            .query(material_progress::REVISION)
                            .await
                            .map_err(|error| {
                                js_error("Reading material progress revision", error)
                            })?;
                        #[derive(Deserialize)]
                        struct Revision {
                            revision: u32,
                        }
                        let rows: Vec<Revision> = decode_rows(raw)?;
                        let [row] = rows.as_slice() else {
                            return Err(PersonalHistoryError::Validation(
                                "Missing material progress revision".into(),
                            )
                            .into());
                        };
                        if row.revision != refresh.revision {
                            return Ok(false);
                        }
                        for statement in statements {
                            transaction
                                .connection()
                                .execute_prepared(
                                    &statement.sql,
                                    &parameters(&statement.parameters)?,
                                    "Saving material progress",
                                )
                                .await?;
                        }
                        Ok(true)
                    }
                    .await;
                    let published = transaction.complete(operation).await?;
                    if published {
                        checkpoint(session.connection(), "Checkpointing material progress").await?;
                    }
                    Ok(published)
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), DbError> {
        let plan = checkpoint_plan(&checkpoints).map_err(PersonalHistoryError::Validation)?;
        let items = checkpoints
            .iter()
            .map(|checkpoint| checkpoint.revision.item.clone())
            .collect::<Vec<_>>();
        let source = source_revision_plan(&items).map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let params = parameters(&source.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &source.sql,
                                &params,
                                "Verifying recognition source revisions",
                            )
                            .await?;
                        let params = parameters(&plan.parameters)?;
                        transaction
                            .connection()
                            .execute_prepared(
                                &plan.sql,
                                &params,
                                "Saving recognition analysis checkpoints",
                            )
                            .await?;
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing recognition analysis").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn recorded_rows(&self) -> Result<HistoryRows, DbError> {
        let values = self.query(LearningQuery::Evidence { before: None }).await?;
        let rows = values
            .into_iter()
            .map(|value| serde_json::from_value(value).map_err(PersonalHistoryError::Json))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(HistoryRows::new(rows))
    }

    pub async fn recorded_session_count(&self) -> Result<u64, DbError> {
        let rows = self
            .query(LearningQuery::Overview {
                period: Default::default(),
            })
            .await?;
        rows.first()
            .and_then(|row| row["sessions"].as_u64())
            .ok_or_else(|| PersonalHistoryError::InvalidSessionCount.into())
    }

    pub async fn recorded_outcome_summary(&self) -> Result<PracticeOutcomeSummary, DbError> {
        let rows = self.recorded_rows().await?;
        PracticeOutcomeSummary::from_evidence_rows(
            rows.as_slice()
                .iter()
                .map(|row| (row.session_id.as_str(), row.evidence.as_str())),
        )
        .map_err(DbError::from)
    }

    pub async fn word_sets(&self) -> Result<Option<Vec<UserWordSet>>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    read_word_sets(session.connection()).await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn replace_word_sets(&self, change: ReplaceWordSets) -> Result<(), DbError> {
        let statements = change
            .statements()
            .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = async {
                        let current = read_word_sets(transaction.connection()).await?;
                        change
                            .check_current(&current)
                            .map_err(PersonalHistoryError::Validation)?;
                        for statement in statements {
                            let params = parameters(&statement.parameters)?;
                            transaction
                                .connection()
                                .execute_prepared(
                                    statement.sql,
                                    &params,
                                    "Writing Word Set records",
                                )
                                .await?;
                        }
                        if read_word_sets(transaction.connection()).await? != change.replacement {
                            return Err(PersonalHistoryError::WordSetReadBack("transaction").into());
                        }
                        Ok(())
                    }
                    .await;
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing Word Sets").await
                }
                .await;
                session.finish(result).await?;
                let reopened = database.connect().await?;
                let verified = async {
                    if read_word_sets(reopened.connection()).await? != change.replacement {
                        return Err(PersonalHistoryError::WordSetReadBack("commit").into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }

    pub async fn erase(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE).await
    }

    pub async fn erase_progress(&self) -> Result<(), DbError> {
        self.erase_statements(schema::ERASE_PROGRESS).await
    }

    async fn erase_statements(&self, statements: &'static str) -> Result<(), DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let mut session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    let mut transaction = session.begin_transaction().await?;
                    let operation = transaction
                        .connection()
                        .query(statements)
                        .await
                        .map_err(|error| js_error("Erasing learning events", error))
                        .map(|_| ());
                    transaction.complete(operation).await?;
                    checkpoint(session.connection(), "Checkpointing learning data").await
                }
                .await;
                session.finish(result).await
            })
            .await
    }

    pub async fn export_snapshot(&self) -> Result<Vec<u8>, DbError> {
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let session = database.connect().await?;
                let result = async {
                    initialize(session.connection()).await?;
                    checkpoint(session.connection(), "Checkpointing learning database").await
                }
                .await;
                session.finish(result).await?;
                read_snapshot_bytes(database.storage().map_err(SnapshotError::from)?)
                    .await
                    .map_err(DbError::from)
            })
            .await
    }

    pub async fn import_simulation_batch(
        &self,
        rows: Vec<crate::contracts::HistoryRow>,
        mut progress: impl FnMut(usize, usize) + 'static,
        mut diagnostic: impl FnMut(crate::learning::simulation::SimulationWorkerEvent) + 'static,
    ) -> Result<(), DbError> {
        use crate::learning::simulation::SimulationWorkerEvent;
        let mut builder = crate::learning::simulation::SimulationBatchBuilder::default();
        let window = web_sys::window();
        let clock = window.as_ref().and_then(|window| window.performance());
        let mut slice_started = clock.as_ref().map(|clock| clock.now());
        for row in &rows {
            builder
                .push_observed(
                    row,
                    || clock.as_ref().map(|clock| clock.now()),
                    |operation, elapsed_ms| {
                        diagnostic(SimulationWorkerEvent::HostWork {
                            operation,
                            elapsed_ms,
                        })
                    },
                )
                .map_err(PersonalHistoryError::Validation)?;
            if let Some((window, clock)) = window.as_ref().zip(clock.as_ref()) {
                if slice_started.is_some_and(|start| clock.now() - start >= 12.0) {
                    super::super::deadline::yield_to_browser(window).await?;
                    slice_started = Some(clock.now());
                }
            }
        }
        let batch = observe_host_work(
            crate::learning::simulation::SimulationHostOperation::BatchPlanning,
            &mut diagnostic,
            || builder.finish(),
        )
        .map_err(PersonalHistoryError::Validation)?;
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                diagnostic(SimulationWorkerEvent::Payload {
                    estimated_bytes: batch
                        .inserts
                        .iter()
                        .map(|insert| insert.parameter_payload_bytes())
                        .sum(),
                    largest_parameter_bytes: batch
                        .inserts
                        .iter()
                        .map(|insert| insert.largest_parameter_bytes())
                        .max()
                        .unwrap_or(0),
                });
                let mut session = database.connect().await?;
                diagnostic(SimulationWorkerEvent::Opened);
                let result = import_learning_batch(&mut session, &batch, &mut progress, &mut diagnostic, true).await;
                let result = session
                    .finish_observed(result, |elapsed_ms, failed| {
                        diagnostic(SimulationWorkerEvent::Cleanup { elapsed_ms, failed });
                    })
                    .await;
                // The worker has been terminated before the recovery connection is opened.
                // Keep the same exclusive HistoryLock across verification and retry.
                match result {
                    Err(original) if original.is_memory_trap() || original.is_arrow_import_failure() => {
                        diagnostic(SimulationWorkerEvent::RecoveryStarted);
                        log::warn!(
                            "Simulator recoverable import failure; reopening once to verify {} event markers",
                            rows.len()
                        );
                        let recovered = recover_simulation_batch(
                            &database,
                            &rows,
                            &batch,
                            &mut progress,
                            &mut diagnostic,
                        )
                        .await;
                        match recovered {
                            Ok(()) => {
                                diagnostic(SimulationWorkerEvent::RecoveryCompleted);
                                Ok(())
                            }
                            Err(recovery) => Err(PersonalHistoryError::SimulationRecovery {
                                original: Box::new(original),
                                recovery: Box::new(recovery),
                            }
                            .into()),
                        }
                    }
                    result => result,
                }
            })
            .await
    }

    pub async fn commit(&self, id: &str, evidence: &str) -> Result<(), DbError> {
        let plan = recording_plan(id, evidence).map_err(PersonalHistoryError::Recording)?;
        let mut plan: Vec<_> = plan
            .into_iter()
            .map(|statement| crate::learning::simulation::BatchInsert {
                sql: statement.sql.into(),
                operation: "Recording learning evidence",
                parameters: statement.parameters,
            })
            .collect();
        // Fixed-table order keeps parent event/attempt rows ahead of observations,
        // while allowing compatible live rows to share an IPC transfer.
        plan.sort_by_key(crate::learning::arrow::Layout::of);
        let id = id.to_owned();
        let evidence = evidence.to_owned();
        let database = self.database.clone();
        self.lock
            .run(move || async move {
                let first = write_learning_event(&database, &id, &evidence, &plan, true).await;
                match first {
                    Err(original) if original.is_arrow_import_failure() => {
                        // The first worker is closed. The fresh transaction checks the exact
                        // event marker before writing anything, under the same history lock.
                        write_learning_event(&database, &id, &evidence, &plan, false)
                            .await
                            .map_err(|recovery| PersonalHistoryError::LearningRecovery {
                                original: Box::new(original),
                                recovery: Box::new(recovery),
                            })?;
                    }
                    result => result?,
                }
                let reopened = database.connect().await?;
                let verified = async {
                    if read_event(reopened.connection(), &id).await?.as_deref()
                        != Some(evidence.as_str())
                    {
                        return Err(PersonalHistoryError::EventReadBack(id.clone()).into());
                    }
                    Ok(())
                }
                .await;
                reopened.finish(verified).await
            })
            .await
    }
}

async fn write_learning_event(
    database: &PersonalDatabase,
    id: &str,
    evidence: &str,
    plan: &[crate::learning::simulation::BatchInsert],
    use_arrow: bool,
) -> Result<(), DbError> {
    let mut session = database.connect().await?;
    let result = async {
        initialize(session.connection()).await?;
        let mut transaction = session.begin_transaction().await?;
        let operation = async {
            if let Some(saved) = read_event(transaction.connection(), id).await? {
                return if saved == evidence {
                    Ok(())
                } else {
                    Err(PersonalHistoryError::ConflictingEvent(id.to_owned()).into())
                };
            }
            execute_learning_inserts(
                transaction.connection(),
                plan,
                use_arrow,
                &mut |_, _| {},
                &mut |_| {},
            )
            .await?;
            let event = LearningEvent::decode(evidence).map_err(PersonalHistoryError::Recording)?;
            update_recognition(transaction.connection(), &event).await
        }
        .await;
        transaction.complete(operation).await?;
        checkpoint(session.connection(), "Checkpointing learning event").await
    }
    .await;
    session.finish(result).await
}

/// Count completed original INSERT groups, not SQL statements or committed rows.
fn observe_host_work<T>(
    operation: crate::learning::simulation::SimulationHostOperation,
    diagnostic: &mut impl FnMut(crate::learning::simulation::SimulationWorkerEvent),
    work: impl FnOnce() -> T,
) -> T {
    let clock = web_sys::window().and_then(|window| window.performance());
    let start = clock.as_ref().map(|clock| clock.now());
    let result = work();
    if let Some((clock, start)) = clock.as_ref().zip(start) {
        let elapsed_ms = (clock.now() - start).max(0.0) as u64;
        if elapsed_ms >= 50 {
            diagnostic(
                crate::learning::simulation::SimulationWorkerEvent::HostWork {
                    operation,
                    elapsed_ms,
                },
            );
        }
    }
    result
}

/// Arrow coalesces groups; the fallback can expand one group into many statements.
async fn execute_learning_inserts(
    connection: &DbConnection,
    inserts: &[crate::learning::simulation::BatchInsert],
    use_arrow: bool,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(crate::learning::simulation::SimulationWorkerEvent),
) -> Result<(), DbError> {
    use crate::learning::arrow::{EncodeError, Layout, encode, group_end};
    use crate::learning::simulation::{
        ArrowFallbackReason, BatchInsert, SimulationHostOperation, SimulationWorkerEvent,
    };
    let clock = web_sys::window().and_then(|window| window.performance());
    let now = || clock.as_ref().map(|clock| clock.now());
    let elapsed = |start: Option<f64>| {
        now()
            .zip(start)
            .map(|(end, start)| (end - start).max(0.0) as u64)
    };
    let mut prepared_steps = 0usize;
    let result = async {
        let mut index = 0;
        while index < inserts.len() {
            let mut count = 1;
            let layout = use_arrow.then(|| Layout::of(&inserts[index])).flatten();
            if use_arrow && layout.is_none() {
                log::warn!("Learning Arrow layout validation failed; source group={index}");
                diagnostic(SimulationWorkerEvent::ArrowFallback(ArrowFallbackReason::Layout));
            }
            if let Some(layout) = layout {
                count = group_end(&inserts[index..], layout);
                let group = &inserts[index..index + count];
                if layout.should_transfer(group) {
                    let started = now();
                    let encoded = encode(layout, group);
                    if let Some(elapsed_ms) = elapsed(started).filter(|ms| *ms >= 50) {
                        diagnostic(SimulationWorkerEvent::HostWork {
                            operation: SimulationHostOperation::ArrowEncoding,
                            elapsed_ms,
                        });
                    }
                    let encoding_ms = elapsed(started);
                    match encoded {
                        Ok(encoded) => {
                            let ipc = observe_host_work(
                                SimulationHostOperation::ArrowBufferCopy,
                                diagnostic,
                                || js_sys::Uint8Array::from(encoded.as_slice()),
                            );
                            drop(encoded);
                            // The vendor transfers ipc.buffer, so measure before awaiting.
                            let bytes = ipc.length() as usize;
                            let started = now();
                            let result = connection.insert_learning_arrow(layout, &ipc).await;
                            if result.is_ok() {
                                log::trace!("Learning Arrow group: {layout:?}; source_groups={count}; encoded_ipc_bytes={bytes}");
                            } else {
                                log::warn!("Learning Arrow import failed: {layout:?}; source_groups={count}; encoded_ipc_bytes={bytes}");
                            }
                            diagnostic(SimulationWorkerEvent::ArrowTransfer {
                                bytes,
                                encoding_ms,
                                ingestion_ms: elapsed(started),
                                failed: result.is_err(),
                            });
                            result.map_err(|error| DbError::ArrowImport(Box::new(error)))?;
                            index += count;
                            progress(index, inserts.len());
                            continue;
                        }
                        Err(error) => {
                            // Encoding failed on the host, before worker mutation.
                            let reason = match &error {
                                EncodeError::Layout => ArrowFallbackReason::Layout,
                                EncodeError::Budget(bytes) => ArrowFallbackReason::Budget { bytes: *bytes },
                                EncodeError::Codec(_) => ArrowFallbackReason::Codec,
                            };
                            log::warn!("Learning Arrow encoding fallback: {error}; layout={layout:?}; groups={count}");
                            diagnostic(SimulationWorkerEvent::ArrowFallback(reason));
                        }
                    }
                }
            }
            for insert in &inserts[index..index + count] {
                let steps = observe_host_work(
                    SimulationHostOperation::PreparedPlanning,
                    diagnostic,
                    || crate::learning::payload::bounded_insert(BatchInsert {
                        sql: insert.sql.clone(),
                        operation: insert.operation,
                        parameters: insert.parameters.clone(),
                    }),
                )
                .map_err(PersonalHistoryError::Validation)?;
                for step in steps {
                    prepared_steps += 1;
                    execute_bounded_insert(connection, &step).await?;
                }
                index += 1;
                progress(index, inserts.len());
            }
        }
        Ok(())
    }
    .await;
    // One diagnostic dispatch for the fallback work, including an attempted failed step.
    if prepared_steps > 0 {
        diagnostic(SimulationWorkerEvent::PreparedInserts {
            steps: prepared_steps,
        });
    }
    result
}

async fn execute_bounded_insert(
    connection: &DbConnection,
    insert: &crate::learning::simulation::BatchInsert,
) -> Result<(), DbError> {
    let params = parameters(&insert.parameters)?;
    let bytes = JSON::stringify(params.as_ref())
        .map_err(|error| js_error("Measuring learning parameter JSON", error))?
        .as_string()
        .ok_or_else(|| {
            PersonalHistoryError::Validation("Missing serialized learning parameters".into())
        })?
        .len();
    if bytes > crate::learning::payload::MAX_PARAMETER_JSON_BYTES {
        return Err(PersonalHistoryError::Validation(format!(
            "Learning parameter JSON exceeds transport limit: {bytes} bytes"
        ))
        .into());
    }
    connection
        .execute_prepared(&insert.sql, &params, insert.operation)
        .await?;
    Ok(())
}

fn parameters(values: &[Value]) -> Result<Array, DbError> {
    let result = Array::new();
    for value in values {
        let parameter = if value.is_null() {
            JsValue::NULL
        } else {
            serde_wasm_bindgen::to_value(value).map_err(PersonalHistoryError::Serialization)?
        };
        result.push(&parameter);
    }
    Ok(result)
}

fn decode_rows<T: DeserializeOwned>(rows: JsValue) -> Result<T, DbError> {
    serde_wasm_bindgen::from_value(rows)
        .map_err(|error| PersonalHistoryError::Serialization(error).into())
}

async fn initialize(connection: &DbConnection) -> Result<(), DbError> {
    connection
        .query(schema::INITIALIZE)
        .await
        .map_err(|error| js_error("Initializing learning schema", error))?;
    Ok(())
}

async fn checkpoint(connection: &DbConnection, operation: &'static str) -> Result<(), DbError> {
    connection
        .query("CHECKPOINT")
        .await
        .map_err(|error| js_error(operation, error))?;
    Ok(())
}

async fn recover_simulation_batch(
    database: &PersonalDatabase,
    rows: &[crate::contracts::HistoryRow],
    batch: &crate::learning::simulation::SimulationBatch,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(crate::learning::simulation::SimulationWorkerEvent),
) -> Result<(), DbError> {
    use crate::learning::simulation::{BatchDurability, SimulationWorkerEvent, batch_durability};
    let mut session = database.connect().await?;
    diagnostic(SimulationWorkerEvent::Opened);
    let result = async {
        initialize(session.connection()).await?;
        let mut matching = 0;
        let mut missing = 0;
        for row in rows {
            match read_event(session.connection(), &row.session_id).await? {
                Some(saved) if saved == row.evidence => matching += 1,
                None => missing += 1,
                Some(_) => return Err(PersonalHistoryError::InconsistentSimulationBatch.into()),
            }
        }
        // Event markers, attempts, observations, projections and source revisions are
        // written in one transaction. Exact markers distinguish committed from absent.
        match batch_durability(rows.len(), matching, missing) {
            BatchDurability::Committed => {
                log::info!(
                    "Simulator recovery: all {} event markers committed; checkpoint only",
                    matching
                );
                checkpoint(
                    session.connection(),
                    "Checkpointing recovered simulation batch",
                )
                .await
            }
            BatchDurability::Absent => {
                log::info!("Simulator recovery: batch absent; retrying once");
                import_learning_batch(&mut session, batch, progress, diagnostic, false).await
            }
            BatchDurability::Inconsistent => {
                Err(PersonalHistoryError::InconsistentSimulationBatch.into())
            }
        }
    }
    .await;
    session
        .finish_observed(result, |elapsed_ms, failed| {
            diagnostic(SimulationWorkerEvent::Cleanup { elapsed_ms, failed });
        })
        .await
}

async fn import_learning_batch(
    session: &mut super::super::personal_storage::PersonalDatabaseSession,
    batch: &crate::learning::simulation::SimulationBatch,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(crate::learning::simulation::SimulationWorkerEvent),
    use_arrow: bool,
) -> Result<(), DbError> {
    use crate::learning::simulation::{
        RECOGNITION_GROUP_ITEMS, group_projection_values, recognition_group_plan,
        save_recognition_group,
    };
    initialize(session.connection()).await?;
    let mut transaction = session.begin_transaction().await?;
    let operation = async {
        let mut total = batch.inserts.len()
            + 2 * batch.affected.len().div_ceil(RECOGNITION_GROUP_ITEMS)
            + batch.affected.len().div_ceil(ANALYSIS_BATCH_ITEMS);
        progress(0, total);
        let payload_bytes: usize = batch.inserts.iter().map(|insert| insert.parameter_payload_bytes()).sum();
        let largest_parameter = batch.inserts.iter().map(|insert| insert.largest_parameter_bytes()).max().unwrap_or(0);
        log::debug!("Simulator worker batch: {} planned insert groups, {} estimated parameter bytes, largest parameter {} bytes, {} affected identities", batch.inserts.len(), payload_bytes, largest_parameter, batch.affected.len());
        execute_learning_inserts(transaction.connection(), &batch.inserts, use_arrow, &mut |done, _| {
            progress(done, total);
        }, diagnostic).await?;
        let mut completed = batch.inserts.len();
        let affected = batch.affected.iter().map(|(item, as_of)| (item.clone(), *as_of)).collect::<Vec<_>>();
        for group in affected.chunks(RECOGNITION_GROUP_ITEMS) {
            let plan = recognition_group_plan(group).map_err(PersonalHistoryError::Validation)?;
            let raw = transaction.connection().execute_prepared(
                &plan.sql, &parameters(&plan.parameters)?, "Reading grouped recognition evidence",
            ).await?;
            completed += 1;
            let decoded = decode_rows(raw)?;
            let projected = observe_host_work(
                crate::learning::simulation::SimulationHostOperation::RecognitionProjection,
                diagnostic,
                || group_projection_values(group, decoded),
            ).map_err(PersonalHistoryError::Validation)?;
            let projections = match projected {
                Some(values) => values,
                None => {
                    // Fall back without truncating an identity's evidence or changing its score.
                    total += group.len();
                    progress(completed, total);
                    let mut values = Vec::with_capacity(group.len());
                    for (item, as_of) in group {
                        let params = parameters(&[Value::String(item.domain().into()), Value::String(item.key())])?;
                        let raw = transaction.connection().execute_prepared(
                            schema::ITEM_RECOGNITION_EVIDENCE, &params, "Reading dense recognition evidence",
                        ).await?;
                        let decoded = decode_rows(raw)?;
                        values.push(observe_host_work(
                            crate::learning::simulation::SimulationHostOperation::RecognitionProjection,
                            diagnostic,
                            || project_rows(item, decoded, *as_of),
                        ).map_err(PersonalHistoryError::Validation)?);
                        completed += 1;
                        progress(completed, total);
                    }
                    values
                }
            };
            progress(completed, total);
            let save = save_recognition_group(&projections).map_err(PersonalHistoryError::Validation)?;
            transaction.connection().execute_prepared(
                &save.sql, &parameters(&save.parameters)?, "Saving grouped recognition projections",
            ).await?;
            completed += 1;
            progress(completed, total);
        }
        let items = affected.into_iter().map(|(item, _)| item).collect::<Vec<_>>();
        mark_material_dirty(transaction.connection(), &items).await?;
        for items in items.chunks(ANALYSIS_BATCH_ITEMS) {
            let source = source_revision_plan(items).map_err(PersonalHistoryError::Validation)?;
            transaction.connection().execute_prepared(
                &source.sql, &parameters(&source.parameters)?, "Updating recognition source revision",
            ).await?;
            completed += 1;
            progress(completed, total);
        }
        log::debug!("Simulator batch completed {} import work units before commit", completed);
        Ok(())
    }.await;
    transaction.complete(operation).await?;
    checkpoint(session.connection(), "Checkpointing simulation batch").await
}

async fn read_event(connection: &DbConnection, id: &str) -> Result<Option<String>, DbError> {
    let params = parameters(&[Value::String(id.into())])?;
    let rows = connection
        .execute_prepared(schema::READ_EVENT, &params, "Reading learning event")
        .await?;
    let records: Vec<StoredEvidence> = decode_rows(rows)?;
    Ok(records.into_iter().next().map(|row| row.evidence))
}

async fn read_word_sets(connection: &DbConnection) -> Result<Option<Vec<UserWordSet>>, DbError> {
    async fn rows<T: DeserializeOwned>(
        connection: &DbConnection,
        sql: &str,
    ) -> Result<Vec<T>, DbError> {
        let raw = connection
            .execute_prepared(sql, &Array::new(), "Reading Word Set records")
            .await?;
        decode_rows(raw)
    }

    let state = rows(connection, READ_STATE).await?;
    let sets = rows(connection, READ_SETS).await?;
    let members = rows(connection, READ_MEMBERS).await?;
    word_sets::assemble(state, sets, members)
        .map_err(|error| PersonalHistoryError::Validation(error).into())
}

async fn update_recognition(
    connection: &DbConnection,
    event: &LearningEvent,
) -> Result<(), DbError> {
    let items = affected_items(event).into_iter().collect::<Vec<_>>();
    for item in &items {
        let params = parameters(&[
            Value::String(item.domain().into()),
            Value::String(item.key()),
        ])?;
        let raw = connection
            .execute_prepared(
                schema::ITEM_RECOGNITION_EVIDENCE,
                &params,
                "Reading recognition evidence",
            )
            .await?;
        let rows = decode_rows(raw)?;
        let values = project_rows(item, rows, event.completed_at.utc_ms)
            .map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&values)?;
        connection
            .execute_prepared(
                schema::SAVE_RECOGNITION,
                &params,
                "Saving recognition projection",
            )
            .await?;
    }
    mark_material_dirty(connection, &items).await?;
    for batch in items.chunks(ANALYSIS_BATCH_ITEMS) {
        let source = source_revision_plan(batch).map_err(PersonalHistoryError::Validation)?;
        let params = parameters(&source.parameters)?;
        connection
            .execute_prepared(&source.sql, &params, "Updating recognition source revision")
            .await?;
    }
    Ok(())
}

async fn mark_material_dirty(
    connection: &DbConnection,
    items: &[zipeek_pedagogy::learning::LearningItem],
) -> Result<(), DbError> {
    for statement in material_progress::dirty_plan(items) {
        connection
            .execute_prepared(
                &statement.sql,
                &parameters(&statement.parameters)?,
                "Invalidating material progress",
            )
            .await?;
    }
    Ok(())
}
