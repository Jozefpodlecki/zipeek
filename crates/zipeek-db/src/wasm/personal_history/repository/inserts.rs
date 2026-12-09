use js_sys::{JSON, Uint8Array};
use crate::learning::arrow::{EncodeError, Layout, encode, group_end};
use crate::learning::payload::{bounded_insert, MAX_PARAMETER_JSON_BYTES};
use crate::learning::simulation::{ArrowFallbackReason, BatchInsert, SimulationHostOperation, SimulationWorkerEvent};
use crate::wasm::{DbError, duckdb_api::DbConnection, error::js_error};
use super::super::PersonalHistoryError;
use super::connection::parameters;

pub(super) fn observe_host_work<T>(
    operation: SimulationHostOperation,
    diagnostic: &mut impl FnMut(SimulationWorkerEvent),
    work: impl FnOnce() -> T,
) -> T {
    let clock = web_sys::window().and_then(|window| window.performance());
    let start = clock.as_ref().map(|clock| clock.now());
    let result = work();
    if let Some((clock, start)) = clock.as_ref().zip(start) {
        let elapsed_ms = (clock.now() - start).max(0.0) as u64;
        if elapsed_ms >= 50 {
            diagnostic(
                SimulationWorkerEvent::HostWork {
                    operation,
                    elapsed_ms,
                },
            );
        }
    }
    result
}

pub(super) async fn execute_learning_inserts(
    connection: &DbConnection,
    inserts: &[BatchInsert],
    use_arrow: bool,
    progress: &mut impl FnMut(usize, usize),
    diagnostic: &mut impl FnMut(SimulationWorkerEvent),
) -> Result<(), DbError> {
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
                                || Uint8Array::from(encoded.as_slice()),
                            );
                            drop(encoded);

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
                    || bounded_insert(BatchInsert {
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

    if prepared_steps > 0 {
        diagnostic(SimulationWorkerEvent::PreparedInserts {
            steps: prepared_steps,
        });
    }
    result
}

async fn execute_bounded_insert(
    connection: &DbConnection,
    insert: &BatchInsert,
) -> Result<(), DbError> {
    let params = parameters(&insert.parameters)?;
    let bytes = JSON::stringify(params.as_ref())
        .map_err(|error| js_error("Measuring learning parameter JSON", error))?
        .as_string()
        .ok_or_else(|| {
            PersonalHistoryError::Validation("Missing serialized learning parameters".into())
        })?
        .len();
    if bytes > MAX_PARAMETER_JSON_BYTES {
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
