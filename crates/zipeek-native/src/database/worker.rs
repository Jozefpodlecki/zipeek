use super::connections::{
    NativeConnections, checkpoint_personal, commit_history, dictionary_candidate, dictionary_path,
    export_learning_snapshot, extract_storage_version, open_dictionary_connection,
    open_personal_connection, personal_connection, validate_dictionary_schema,
};
use super::query::{execute_json, export_query_file};
use super::storage;
use super::{DatabaseError, DatabasePaths, fts, reset};
use serde::Deserialize;
use serde_json::Value;
use std::fs::File;
use tokio::sync::{mpsc, oneshot};
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::acquisition::MaterialAcquisition;
use zipeek_db::contracts::{DatabaseInfo, DatabaseStorageInfo, HistoryRow};
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
use zipeek_db::learning::{analysis::AnalysisCheckpoint, queries::LearningQuery};
use zipeek_db::native::Parameters;
use zipeek_db::native::acquisition::NativeMaterialAcquisitions;
use zipeek_db::native::learning::NativeLearningRepository;
#[cfg(debug_assertions)]
use zipeek_db::native::refinement;
use zipeek_db::native::sentence_bank::NativeSentenceBank;
use zipeek_db::query_export::QueryFileRequest;
#[cfg(debug_assertions)]
use zipeek_db::refinement::{RefinementError, RefinementRequest};
use zipeek_db::sentence_bank::{SentenceBankMutation, SentenceBankQuery, SentenceBankResponse};
use zipeek_db::word_sets::{ReplaceWordSets, UserWordSet};

#[derive(Deserialize)]
struct DictionaryMetadata {
    engine: String,
    row_count: u32,
}

#[derive(Deserialize)]
struct StorageTags {
    tags: String,
}

pub enum Request {
    #[cfg(debug_assertions)]
    Refinement(
        RefinementRequest,
        oneshot::Sender<Result<Value, RefinementError>>,
    ),
    Checkpoint(oneshot::Sender<Result<(), String>>),
    Open(oneshot::Sender<Result<DatabaseInfo, DatabaseError>>),
    DictionaryStorageInfo(oneshot::Sender<Result<DatabaseStorageInfo, String>>),
    DictionaryStorageReveal(oneshot::Sender<Result<(), String>>),
    #[cfg(debug_assertions)]
    RebuildFts(oneshot::Sender<Result<(), String>>),
    Query(
        String,
        Vec<Value>,
        oneshot::Sender<Result<Vec<Value>, String>>,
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
    SentenceBankMutate(SentenceBankMutation, oneshot::Sender<Result<(), String>>),
    ResetPersonal(oneshot::Sender<Result<(), String>>),
}

pub fn worker(mut rx: mpsc::Receiver<Request>, paths: DatabasePaths) {
    let DatabasePaths {
        dictionary_resource: resource,
        personal,
        extension_resource: extension,
        staged_dictionary,
        staged_extension,
    } = paths;
    let mut connections: Option<NativeConnections> = None;
    let mut active_dictionary_path = None;
    let mut native_fts = None;
    while let Some(request) = rx.blocking_recv() {
        match request {
            Request::DictionaryStorageInfo(reply) => {
                let path = active_dictionary_path.clone().unwrap_or_else(|| {
                    dictionary_candidate(resource.as_deref(), &staged_dictionary)
                });
                let result = storage::inspect(&path, cfg!(debug_assertions))
                    .map_err(|error| error.to_string());
                let _ = reply.send(result);
            }
            Request::DictionaryStorageReveal(reply) => {
                let path = active_dictionary_path.clone().unwrap_or_else(|| {
                    dictionary_candidate(resource.as_deref(), &staged_dictionary)
                });
                let result = storage::reveal(&path).map_err(|error| error.to_string());
                let _ = reply.send(result);
            }
            #[cfg(debug_assertions)]
            Request::Refinement(request, reply) => {
                let result = connections
                    .as_ref()
                    .ok_or(RefinementError::Unavailable)
                    .and_then(|connections| {
                        if matches!(
                            request,
                            RefinementRequest::Initialize | RefinementRequest::Prepare
                        ) {
                            validate_dictionary_schema(&connections.dictionary)
                                .map_err(RefinementError::Database)?;
                        }
                        refinement::handle(&connections.dictionary, request)
                    });
                let _ = reply.send(result);
            }
            Request::Open(reply) => {
                let result = (|| -> Result<DatabaseInfo, DatabaseError> {
                    if let Some(existing) = &connections
                        && let Err(error) = validate_dictionary_schema(&existing.dictionary)
                            .and_then(|_| {
                                fts::validate(&existing.dictionary)
                                    .map_err(|error| error.to_string())
                            })
                    {
                        eprintln!("Reopening incompatible native dictionary: {error}");
                        connections = None;
                    }
                    if connections.is_none() {
                        active_dictionary_path = None;
                        let path = dictionary_path(resource.as_deref(), &staged_dictionary)?;
                        active_dictionary_path = Some(path.clone());
                        let extension_path = extension
                            .as_deref()
                            .filter(|path| path.is_file())
                            .or_else(|| {
                                (cfg!(debug_assertions) && staged_extension.is_file())
                                    .then_some(staged_extension.as_path())
                            });
                        let (dictionary, extension_info) = open_dictionary_connection(
                            &path,
                            cfg!(debug_assertions),
                            extension_path,
                        )?;
                        validate_dictionary_schema(&dictionary)
                            .map_err(DatabaseError::SchemaMismatch)?;
                        fts::validate(&dictionary)?;
                        let personal = personal
                            .as_deref()
                            .map(open_personal_connection)
                            .transpose()?;
                        connections = Some(NativeConnections {
                            dictionary,
                            personal,
                        });
                        native_fts = Some(extension_info);
                    }
                    let dictionary = &connections
                        .as_ref()
                        .ok_or("Native database connections unavailable")?
                        .dictionary;
                    let mut rows = execute_json(
                        dictionary,
                        "SELECT version() AS engine, CAST(count(*) AS INTEGER) AS row_count FROM lexical_entries",
                        &[],
                    )?;
                    let metadata: DictionaryMetadata =
                        serde_json::from_value(rows.pop().ok_or("Dictionary metadata is missing")?)
                            .map_err(|error| error.to_string())?;
                    let mut version_rows = execute_json(
                        dictionary,
                        "SELECT CAST(tags AS VARCHAR) AS tags FROM duckdb_databases() WHERE database_name = current_database()",
                        &[],
                    )?;
                    let tags: StorageTags = serde_json::from_value(
                        version_rows
                            .pop()
                            .ok_or("Dictionary storage tags are missing")?,
                    )
                    .map_err(|error| error.to_string())?;
                    let storage_version = extract_storage_version(&tags.tags)
                        .ok_or("DuckDB did not report an actual dictionary storage version")?;
                    Ok(DatabaseInfo {
                        native_engine: metadata.engine.clone(),
                        engine: metadata.engine,
                        storage_compatibility: storage_version.to_owned(),
                        row_count: metadata.row_count,
                        download: None,
                        native_fts: native_fts.clone(),
                    })
                })();
                let _ = reply.send(result);
            }
            #[cfg(debug_assertions)]
            Request::RebuildFts(reply) => {
                let result = connections
                    .as_ref()
                    .ok_or_else(|| "Dictionary unavailable".to_owned())
                    .and_then(|connections| fts::rebuild(&connections.dictionary));
                let _ = reply.send(result);
            }
            Request::Checkpoint(reply) => {
                let result = match connections
                    .as_ref()
                    .and_then(|connections| connections.personal.as_ref())
                {
                    Some(connection) => checkpoint_personal(connection),
                    None => Ok(()),
                };
                let _ = reply.send(result);
            }
            Request::Query(sql, params, reply) => {
                let result = connections
                    .as_ref()
                    .ok_or_else(|| "Open native dictionary before querying".to_owned())
                    .and_then(|connections| execute_json(&connections.dictionary, &sql, &params));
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
                    NativeSentenceBank::new(connection)
                        .mutate(change)
                        .map_err(|error| error.to_string())?;
                    checkpoint_personal(connection)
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
