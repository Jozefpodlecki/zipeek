use super::connections::*;
use super::lifecycle::*;
use super::profiling::QueryDiagnostics;
use super::query::*;
use super::schema_validation::SchemaValidation;
use super::storage;
use super::{
    DatabaseError, DatabasePaths, DictionaryAccess, DictionarySource, fts, reset,
    wal::RecoveryCandidate,
};
use serde_json::{Value, json};
use std::{fs::File, sync::Arc, time::Instant};
use tokio::sync::{mpsc, oneshot};
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::acquisition::MaterialAcquisition;
use zipeek_db::contracts::*;
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_db::learning::{analysis::AnalysisCheckpoint, queries::LearningQuery};
use zipeek_db::native::Parameters;
use zipeek_db::native::acquisition::NativeMaterialAcquisitions;
use zipeek_db::native::learning::NativeLearningRepository;
#[cfg(all(feature = "refinement", debug_assertions))]
use zipeek_db::native::refinement::RefinementRepository;
use zipeek_db::native::sentence_bank::*;
use zipeek_db::query_export::QueryFileRequest;
#[cfg(all(feature = "refinement", debug_assertions))]
use zipeek_db::refinement::*;
use zipeek_db::sentence_bank::*;
use zipeek_db::word_sets::*;

pub enum Request {
    #[cfg(all(feature = "refinement", debug_assertions))]
    Refinement(
        RefinementRequest,
        oneshot::Sender<Result<Value, RefinementError>>,
    ),
    Checkpoint(bool, oneshot::Sender<Result<(), String>>),
    Open(oneshot::Sender<Result<DatabaseInfo, DatabaseError>>),
    RemoveDictionaryWal(oneshot::Sender<Result<String, String>>),
    DictionaryStorageInfo(oneshot::Sender<Result<DatabaseStorageInfo, String>>),
    DictionaryStorageReveal(oneshot::Sender<Result<(), String>>),
    #[cfg(all(feature = "refinement", debug_assertions))]
    RebuildFts(oneshot::Sender<Result<(), String>>),
    Query(
        String,
        Vec<Value>,
        Instant,
        oneshot::Sender<Result<Vec<Value>, String>>,
    ),
    InteractiveQuery(
        String,
        Vec<Value>,
        Arc<QueryControl>,
        oneshot::Sender<Result<Vec<Value>, DatabaseError>>,
    ),
    ExportQuery(QueryFileRequest, File, oneshot::Sender<Result<(), String>>),
    CommitHistory(String, String, oneshot::Sender<Result<(), String>>),
    ImportSimulationBatch(Vec<HistoryRow>, oneshot::Sender<Result<(), String>>),
    ReadHistory(oneshot::Sender<Result<Vec<HistoryRow>, String>>),
    LearningQuery(LearningQuery, oneshot::Sender<Result<Vec<Value>, String>>),
    RefreshMaterialProgress(
        MaterialProgressRefresh,
        oneshot::Sender<Result<bool, String>>,
    ),
    SaveAnalysisCheckpoints(Vec<AnalysisCheckpoint>, oneshot::Sender<Result<(), String>>),
    PruneHistory(HistoryPruneRequest, oneshot::Sender<Result<usize, String>>),
    EraseHistory(oneshot::Sender<Result<(), String>>),
    EraseLearningProgress(oneshot::Sender<Result<(), String>>),
    ExportLearningDatabase(oneshot::Sender<Result<Vec<u8>, String>>),
    ReadWordSets(oneshot::Sender<Result<Option<Vec<UserWordSet>>, String>>),
    ReplaceWordSets(ReplaceWordSets, oneshot::Sender<Result<(), String>>),
    MaterialAcquisitions(
        AcquisitionOperation,
        oneshot::Sender<Result<Vec<MaterialAcquisition>, String>>,
    ),
    SentenceBankQuery(
        SentenceBankQuery,
        oneshot::Sender<Result<SentenceBankResponse, String>>,
    ),
    SentenceBankMutate(
        SentenceBankMutation,
        oneshot::Sender<Result<SentenceBankResponse, String>>,
    ),
    ResetPersonal(oneshot::Sender<Result<(), String>>),
}

pub fn worker(
    mut rx: mpsc::Receiver<Request>,
    paths: DatabasePaths,
    schema_validation: SchemaValidation,
) {
    let DatabasePaths {
        dictionary: source,
        personal,
        fts: provider,
        access,
        temporary_directory,
        resources,
        diagnostics_directory,
    } = paths;
    let mut diagnostics = QueryDiagnostics::new(resources, &diagnostics_directory);
    let writable_dictionary = access == DictionaryAccess::DevelopmentWritable;
    let private_dictionary = matches!(&source, DictionarySource::AppPrivate(_));
    let mut connections: Option<NativeConnections> = None;
    #[cfg(all(feature = "refinement", debug_assertions))]
    let mut refinement_schema_validated = false;
    if schema_validation == SchemaValidation::Operational {
        eprintln!(
            "WARN Exhaustive dictionary schema validation skipped at native startup; use zipeek-cli dictionary check. Refinement writes still require the full contract."
        );
    }
    let mut active_dictionary_path = None;
    let mut recovery_candidate: Option<RecoveryCandidate> = None;
    while let Some(request) = rx.blocking_recv() {
        match request {
            Request::DictionaryStorageInfo(reply) => {
                let path = active_dictionary_path
                    .clone()
                    .unwrap_or_else(|| dictionary_candidate(&source));
                let result =
                    storage::inspect(&path, writable_dictionary).map_err(|error| error.to_string());
                let _ = reply.send(result);
            }
            Request::DictionaryStorageReveal(reply) => {
                let path = active_dictionary_path
                    .clone()
                    .unwrap_or_else(|| dictionary_candidate(&source));
                let result = storage::reveal(&path).map_err(|error| error.to_string());
                let _ = reply.send(result);
            }
            #[cfg(all(feature = "refinement", debug_assertions))]
            Request::Refinement(request, reply) => {
                let read_only = matches!(
                    &request,
                    RefinementRequest::Status
                        | RefinementRequest::Entry { .. }
                        | RefinementRequest::Search { .. }
                        | RefinementRequest::History { .. }
                        | RefinementRequest::Categories { .. }
                        | RefinementRequest::Grammar { .. }
                        | RefinementRequest::Raw { .. }
                );
                let result = connections
                    .as_ref()
                    .filter(|_| writable_dictionary || read_only)
                    .ok_or(RefinementError::Unavailable)
                    .and_then(|connections| {
                        if !read_only && !refinement_schema_validated {
                            validate_dictionary_schema(&connections.dictionary)
                                .map_err(RefinementError::Database)?;
                            refinement_schema_validated = true;
                        }
                        RefinementRepository::new(&connections.dictionary)
                            .handle(request)
                            .map_err(RefinementError::from)
                    });
                let _ = reply.send(result);
            }
            Request::RemoveDictionaryWal(reply) => {
                let result = (|| {
                    if private_dictionary {
                        return Err(
                            "Packaged Android dictionary WAL recovery is unavailable".into()
                        );
                    }
                    if connections.is_some() {
                        return Err("Cannot remove a WAL while the database is open".into());
                    }
                    let candidate = recovery_candidate
                        .as_ref()
                        .ok_or("No recoverable dictionary WAL mismatch from the last open")?;
                    let path = dictionary_path(&source)?;
                    let removed = candidate.remove(&path)?;
                    recovery_candidate = None;
                    Ok(removed.display().to_string())
                })();
                let _ = reply.send(result);
            }
            Request::Open(reply) => {
                recovery_candidate = None;
                let result = (|| -> Result<DatabaseInfo, DatabaseError> {
                    let existing = connections.take().filter(|existing| {
                        match fts::validate(&existing.dictionary) {
                            Ok(()) => true,
                            Err(error) => {
                                eprintln!("Reopening incompatible native dictionary: {error}");
                                false
                            }
                        }
                    });
                    let candidate = match existing {
                        Some(existing) => existing,
                        None => {
                            active_dictionary_path = None;
                            #[cfg(all(feature = "refinement", debug_assertions))]
                            {
                                refinement_schema_validated = false;
                            }
                            let path = dictionary_path(&source)?;
                            active_dictionary_path = Some(path.clone());
                            let (dictionary, extension_info) = match open_dictionary_connection(
                                &path,
                                writable_dictionary,
                                &provider,
                                temporary_directory.as_deref(),
                                resources,
                            ) {
                                Ok(opened) => opened,
                                Err(DatabaseError::DictionaryWalMismatch(details))
                                    if private_dictionary =>
                                {
                                    return Err(DatabaseError::Operation(format!(
                                        "Packaged Android dictionary WAL mismatch: {details}"
                                    )));
                                }
                                Err(DatabaseError::DictionaryWalMismatch(details)) => {
                                    match RecoveryCandidate::capture(&path, personal.as_deref()) {
                                        Ok(candidate) => recovery_candidate = Some(candidate),
                                        Err(error) => {
                                            return Err(DatabaseError::Operation(format!(
                                                "{details}; WAL recovery unavailable: {error}"
                                            )));
                                        }
                                    }
                                    return Err(DatabaseError::DictionaryWalMismatch(details));
                                }
                                Err(error) => return Err(error),
                            };
                            if schema_validation == SchemaValidation::Strict {
                                validate_dictionary_schema(&dictionary)
                                    .map_err(DatabaseError::SchemaMismatch)?;
                                #[cfg(all(feature = "refinement", debug_assertions))]
                                {
                                    refinement_schema_validated = true;
                                }
                            }
                            fts::validate(&dictionary)?;
                            let personal = personal
                                .as_deref()
                                .map(|path| {
                                    open_personal_connection(
                                        path,
                                        temporary_directory.as_deref(),
                                        resources.personal,
                                    )
                                })
                                .transpose()?;
                            NativeConnections::new(dictionary, personal, extension_info)
                        }
                    };
                    let info = candidate.info()?;
                    connections = Some(candidate);
                    Ok(info)
                })();
                let _ = reply.send(result);
            }
            #[cfg(all(feature = "refinement", debug_assertions))]
            Request::RebuildFts(reply) => {
                let result = connections
                    .as_ref()
                    .filter(|_| writable_dictionary)
                    .ok_or_else(|| "Writable dictionary unavailable".to_owned())
                    .and_then(|connections| {
                        if !refinement_schema_validated {
                            validate_dictionary_schema(&connections.dictionary)?;
                            refinement_schema_validated = true;
                        }
                        fts::rebuild(&connections.dictionary)
                    });
                let _ = reply.send(result);
            }
            Request::Checkpoint(close, reply) => {
                let result = if let Some(connections) = &connections {
                    let personal_result = connections
                        .personal
                        .as_ref()
                        .map_or(Ok(()), checkpoint_personal);
                    let dictionary_result = if writable_dictionary {
                        connections
                            .dictionary
                            .execute("CHECKPOINT dictionary", Parameters::None)
                            .map(|_| ())
                            .map_err(|error| format!("Checkpoint dictionary: {error}"))
                    } else {
                        Ok(())
                    };
                    personal_result.and(dictionary_result)
                } else {
                    Ok(())
                };
                if close && result.is_ok() {
                    drop(connections.take());
                    let _ = reply.send(result);
                    break;
                }
                let _ = reply.send(result);
            }
            Request::Query(sql, params, queued_at, reply) => {
                let result = connections
                    .as_ref()
                    .ok_or_else(|| "Open native dictionary before querying".to_owned())
                    .and_then(|connections| {
                        execute_queued_json(
                            &connections.dictionary,
                            &sql,
                            &params,
                            queued_at,
                            &mut diagnostics,
                        )
                    });
                let _ = reply.send(result);
            }
            Request::InteractiveQuery(sql, params, control, reply) => {
                let _lease = QueryWorkerGuard::new(&control);
                let result = (|| {
                    control.check()?;
                    let connections = connections.as_ref().ok_or_else(|| {
                        DatabaseError::Operation("Open native dictionary before querying".into())
                    })?;
                    control.admit(connections.dictionary.interrupt_handle())?;
                    execute_interactive_json(
                        &connections.dictionary,
                        &sql,
                        &params,
                        &control,
                        &mut diagnostics,
                    )
                    .map_err(DatabaseError::Operation)
                })();
                let result = control.finish(result);
                let completed_at = Instant::now();
                let started_at = control.started_at();
                diagnostics.record_lifecycle(&json!({
                    "event": "interactive_request_completion",
                    "request_id": control.id(),
                    "scope": control.identity().scope,
                    "generation": control.identity().generation,
                    "operation": "native.dictionary.interactive",
                    "queue_ms": started_at.unwrap_or(completed_at).duration_since(control.queued_at()).as_millis(),
                    "execution_ms": started_at.map(|started| completed_at.duration_since(started).as_millis()),
                    "total_ms": completed_at.duration_since(control.queued_at()).as_millis(),
                    "outcome": control.stop_reason().map_or_else(|| if result.is_ok() { "ok" } else { "failed" }, |reason| reason.label()),
                    "returned_rows": result.as_ref().ok().map(Vec::len),
                }));
                let _ = reply.send(result);
            }
            Request::ExportQuery(request, file, reply) => {
                let result = connections
                    .as_ref()
                    .ok_or_else(|| "Open native dictionary before exporting".to_owned())
                    .and_then(|connections| {
                        export_query_file(&connections.dictionary, request, file)
                    });
                let _ = reply.send(result);
            }
            Request::ImportSimulationBatch(rows, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .import_simulation_batch(&rows)
                        .map_err(|error| error.to_string())?;
                    checkpoint_personal(connection)
                });
                let _ = reply.send(result);
            }
            Request::CommitHistory(id, evidence, reply) => {
                let result = personal_connection(connections.as_ref())
                    .and_then(|connection| commit_history(connection, &id, &evidence));
                let _ = reply.send(result);
            }
            Request::ReadHistory(reply) => {
                let result = personal_connection(connections.as_ref())
                    .and_then(|connection| execute_json(connection,
                        "SELECT event_id AS session_id, evidence_json AS evidence FROM learning_events ORDER BY completed_at_ms DESC,event_id DESC LIMIT 100", &[]))
                    .and_then(|rows| rows.into_iter().map(|row| serde_json::from_value(row).map_err(|error| error.to_string())).collect());
                let _ = reply.send(result);
            }
            Request::LearningQuery(query, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .query(query)
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::RefreshMaterialProgress(refresh, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    let published = NativeLearningRepository::new(connection)
                        .refresh_material_progress(refresh)
                        .map_err(|error| error.to_string())?;
                    if published {
                        connection
                            .execute("CHECKPOINT personal", Parameters::None)
                            .map_err(|error| error.to_string())?;
                    }
                    Ok(published)
                });
                let _ = reply.send(result);
            }
            Request::SaveAnalysisCheckpoints(checkpoints, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .save_analysis_checkpoints(&checkpoints)
                        .map_err(|error| error.to_string())?;
                    connection
                        .execute("CHECKPOINT personal", Parameters::None)
                        .map_err(|error| error.to_string())?;
                    Ok(())
                });
                let _ = reply.send(result);
            }
            Request::ReadWordSets(reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .word_sets()
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::ReplaceWordSets(change, reply) => {
                let result = (|| {
                    let connections = connections
                        .as_ref()
                        .ok_or("Open native database before editing Word Sets")?;
                    let connection = personal_connection(Some(connections))?;
                    NativeLearningRepository::new(connection)
                        .replace_word_sets(&connections.dictionary, change)
                        .map_err(|error| error.to_string())?;
                    connection
                        .execute("CHECKPOINT personal", Parameters::None)
                        .map_err(|error| error.to_string())?;
                    Ok(())
                })();
                let _ = reply.send(result);
            }
            Request::MaterialAcquisitions(operation, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    let rows = NativeMaterialAcquisitions::new(connection)
                        .execute(operation)
                        .map_err(|error| error.to_string())?;
                    checkpoint_personal(connection)?;
                    Ok(rows)
                });
                let _ = reply.send(result);
            }
            Request::SentenceBankQuery(query, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeSentenceBank::new(connection)
                        .query(query)
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::SentenceBankMutate(change, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    let dictionary = &connections
                        .as_ref()
                        .ok_or("Dictionary database is not open")?
                        .dictionary;
                    admit_sentence_change(dictionary, &change)
                        .map_err(|error| error.to_string())?;
                    let response = NativeSentenceBank::new(connection)
                        .mutate(change)
                        .map_err(|error| error.to_string())?;
                    checkpoint_personal(connection)?;
                    Ok(response)
                });
                let _ = reply.send(result);
            }
            Request::ResetPersonal(reply) => {
                let result = reset::reset_personal_database(&mut connections, personal.as_deref());
                if connections.is_none() {
                    active_dictionary_path = None;
                }
                let _ = reply.send(result);
            }
            Request::PruneHistory(request, reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .prune_history(request)
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::EraseHistory(reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .erase()
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::EraseLearningProgress(reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .erase_progress()
                        .map_err(|error| error.to_string())
                });
                let _ = reply.send(result);
            }
            Request::ExportLearningDatabase(reply) => {
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    export_learning_snapshot(
                        connection,
                        personal
                            .as_deref()
                            .ok_or("Personal database path unavailable")?,
                    )
                });
                let _ = reply.send(result);
            }
        }
    }
}
