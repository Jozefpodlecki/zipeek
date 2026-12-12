use super::super::PersonalHistoryError;
use super::PersonalLearningHistory;
use super::connection::{checkpoint, decode_rows, initialize, parameters};
use super::inserts::{execute_learning_inserts, observe_host_work};
use super::material_progress::mark_material_dirty;
use super::query::read_event;
use crate::contracts::HistoryRow;
use crate::learning::simulation::{
    BatchDurability, RECOGNITION_GROUP_ITEMS, SimulationBatch, SimulationBatchBuilder,
    SimulationHostOperation, SimulationWorkerEvent, batch_durability, group_projection_values,
    recognition_group_plan, save_recognition_group,
};
use crate::learning::{analysis::source_revision_plan, projection::project_rows, schema};
use crate::wasm::{
    DbError,
    deadline::yield_to_browser,
    personal_storage::{PersonalDatabase, PersonalDatabaseSession},
};
use serde_json::Value;
use zipeek_pedagogy::learning::analysis::ANALYSIS_BATCH_ITEMS;

impl PersonalLearningHistory {
    pub async fn import_simulation_batch(
        &self,
        rows: Vec<HistoryRow>,
        mut progress: impl FnMut(usize, usize) + 'static,
        mut diagnostic: impl FnMut(SimulationWorkerEvent) + 'static,
    ) -> Result<(), DbError> {
        let mut builder = SimulationBatchBuilder::default();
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
                    yield_to_browser(window).await?;
                    slice_started = Some(clock.now());
                }
            }
        }
        let batch = observe_host_work(
            SimulationHostOperation::BatchPlanning,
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
}

async fn recover_simulation_batch(
    database: &PersonalDatabase,
    rows: &[HistoryRow],
    batch: &SimulationBatch,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(SimulationWorkerEvent),
) -> Result<(), DbError> {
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
    session: &mut PersonalDatabaseSession,
    batch: &SimulationBatch,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(SimulationWorkerEvent),
    use_arrow: bool,
) -> Result<(), DbError> {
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
                SimulationHostOperation::RecognitionProjection,
                diagnostic,
                || group_projection_values(group, decoded),
            ).map_err(PersonalHistoryError::Validation)?;
            let projections = match projected {
                Some(values) => values,
                None => {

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
                            SimulationHostOperation::RecognitionProjection,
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
