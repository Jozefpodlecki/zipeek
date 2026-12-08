use std::error::Error as StdError;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result as FmtResult;
use std::fs::{File, metadata};
use std::io::BufWriter;
use zipeek_db::query_export::{MAX_NATIVE_QUERY_EXPORT_BYTES, QueryExportWriter, QueryFileRequest};

use std::env::var_os;
use std::fs::create_dir_all;
use std::io::ErrorKind;
use std::process::Command;
use std::{
    path::{Path, PathBuf},
    sync::mpsc,
    thread,
};

use serde::Serialize;
use serde_json::Value;
use tauri::{Manager, Runtime};
use zipeek_db::contracts::{DatabaseInfo, HistoryRow, validate_learning_snapshot_size};
use zipeek_db::native::sentence_bank::NativeSentenceBank;
use zipeek_db::native::{Connection, Environment, Parameters, StorageLocation};
use zipeek_db::sentence_bank::{SentenceBankMutation, SentenceBankQuery, SentenceBankResponse};
use zipeek_db::word_sets::{ReplaceWordSets, UserWordSet};

mod reset;
mod operational;
use zipeek_db::refinement::{RefinementRequest, RefinementError};
use zipeek_db::learning::{analysis::AnalysisCheckpoint, queries::LearningQuery, schema};
use zipeek_db::native::learning::NativeLearningRepository;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "details", rename_all = "snake_case")]
pub enum DatabaseError {
    WorkerUnavailable,
    TaskFailure(String),
    Operation(String),
}

impl Display for DatabaseError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        match self {
            Self::WorkerUnavailable => formatter.write_str("Native database worker exited"),
            Self::TaskFailure(message) | Self::Operation(message) => formatter.write_str(message),
        }
    }
}

impl StdError for DatabaseError {}

enum Request {
    #[cfg(debug_assertions)]
    Refinement(RefinementRequest, mpsc::Sender<Result<Value, RefinementError>>),
    Checkpoint(mpsc::Sender<Result<(), String>>),
    Open(mpsc::Sender<Result<DatabaseInfo, String>>),
    Query(String, Vec<Value>, mpsc::Sender<Result<Vec<Value>, String>>),
    ExportQuery(QueryFileRequest, File, mpsc::Sender<Result<(), String>>),
    CommitHistory(String, String, mpsc::Sender<Result<(), String>>),
    ImportSimulationBatch(Vec<HistoryRow>, mpsc::Sender<Result<(), String>>),
    ReadHistory(mpsc::Sender<Result<Vec<HistoryRow>, String>>),
    LearningQuery(LearningQuery, mpsc::Sender<Result<Vec<Value>, String>>),
    SaveAnalysisCheckpoints(Vec<AnalysisCheckpoint>, mpsc::Sender<Result<(), String>>),
    EraseHistory(mpsc::Sender<Result<(), String>>),
    EraseLearningProgress(mpsc::Sender<Result<(), String>>),
    ExportLearningDatabase(mpsc::Sender<Result<Vec<u8>, String>>),
    ReadWordSets(mpsc::Sender<Result<Option<Vec<UserWordSet>>, String>>),
    ReplaceWordSets(ReplaceWordSets, mpsc::Sender<Result<(), String>>),
    SentenceBankQuery(
        SentenceBankQuery,
        mpsc::Sender<Result<SentenceBankResponse, String>>,
    ),
    SentenceBankMutate(SentenceBankMutation, mpsc::Sender<Result<(), String>>),
    ResetPersonal(mpsc::Sender<Result<(), String>>),
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PersonalStorageInfo {
    pub path: String,
    pub exists: bool,
    pub size_bytes: Option<u64>,
}

#[derive(Clone)]
pub struct NativeDatabase {
    tx: mpsc::Sender<Request>,
    personal_path: Option<PathBuf>,
}

impl NativeDatabase {
    #[cfg(debug_assertions)]
    pub async fn refinement(&self, request: RefinementRequest) -> Result<Value, RefinementError> {
        let (sender, receiver) = mpsc::channel();
        self.tx.send(Request::Refinement(request,sender)).map_err(|_| RefinementError::Unavailable)?;
        tauri::async_runtime::spawn_blocking(move || receiver.recv()).await.map_err(|error| RefinementError::Database(error.to_string()))?.map_err(|_| RefinementError::Unavailable)?
    }
    pub async fn checkpoint(&self) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::Checkpoint(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }
    pub fn personal_storage_info(&self) -> Result<PersonalStorageInfo, DatabaseError> {
        let path = self.personal_path.as_ref().ok_or_else(|| {
            DatabaseError::Operation("Native personal database directory unavailable".into())
        })?;
        let metadata = match metadata(path) {
            Ok(metadata) => Some(metadata),
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(DatabaseError::Operation(error.to_string())),
        };
        Ok(PersonalStorageInfo {
            path: path.display().to_string(),
            exists: metadata.is_some(),
            size_bytes: metadata.map(|metadata| metadata.len()),
        })
    }

    pub fn reveal_personal_storage(&self) -> Result<(), DatabaseError> {
        let path = self.personal_path.as_ref().ok_or_else(|| {
            DatabaseError::Operation("Native personal database directory unavailable".into())
        })?;
        let directory = path
            .parent()
            .ok_or_else(|| DatabaseError::Operation("Invalid personal database location".into()))?;
        if !directory.is_dir() {
            return Err(DatabaseError::Operation(
                "Personal database directory does not exist yet".into(),
            ));
        }
        #[cfg(target_os = "windows")]
        let result = if path.is_file() {
            Command::new("explorer.exe")
                .arg("/select,")
                .arg(path)
                .spawn()
        } else {
            Command::new("explorer.exe").arg(directory).spawn()
        };
        #[cfg(target_os = "macos")]
        let result = if path.is_file() {
            Command::new("open").arg("-R").arg(path).spawn()
        } else {
            Command::new("open").arg(directory).spawn()
        };
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let result = Command::new("xdg-open").arg(directory).spawn();
        result
            .map(|_| ())
            .map_err(|error| DatabaseError::Operation(error.to_string()))
    }
    pub fn new<R: Runtime>(app: &tauri::AppHandle<R>) -> Self {
        let resource = app
            .path()
            .resolve(
                "dictionary/hanzi.duckdb",
                tauri::path::BaseDirectory::Resource,
            )
            .ok();
        let personal = app
            .path()
            .app_local_data_dir()
            .ok()
            .map(|dir| dir.join("zipeek-personal.duckdb"));
        let personal_path = personal.clone();
        let (tx, rx) = mpsc::channel();
        thread::Builder::new()
            .name("zipeek-native-duckdb".into())
            .spawn(move || worker(rx, resource, personal))
            .expect("database worker thread");
        Self { tx, personal_path }
    }

    pub async fn open(&self) -> Result<DatabaseInfo, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::Open(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn import_simulation_batch(
        &self,
        rows: Vec<HistoryRow>,
    ) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ImportSimulationBatch(rows, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn commit_history(
        &self,
        session_id: String,
        evidence: String,
    ) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::CommitHistory(session_id, evidence, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn history_rows(&self) -> Result<Vec<HistoryRow>, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ReadHistory(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn learning_query(&self, query: LearningQuery) -> Result<Vec<Value>, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::LearningQuery(query, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::SaveAnalysisCheckpoints(checkpoints, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn reset_personal_data(&self) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ResetPersonal(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn erase_history(&self) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::EraseHistory(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn erase_learning_progress(&self) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::EraseLearningProgress(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn export_learning_database(&self) -> Result<Vec<u8>, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ExportLearningDatabase(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn read_word_sets(&self) -> Result<Option<Vec<UserWordSet>>, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ReadWordSets(tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn replace_word_sets(&self, change: ReplaceWordSets) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ReplaceWordSets(change, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn sentence_bank_query(
        &self,
        query: SentenceBankQuery,
    ) -> Result<SentenceBankResponse, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::SentenceBankQuery(query, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn sentence_bank_mutate(
        &self,
        change: SentenceBankMutation,
    ) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::SentenceBankMutate(change, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn export_query(
        &self,
        request: QueryFileRequest,
        file: File,
    ) -> Result<(), DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::ExportQuery(request, file, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    pub async fn query(
        &self,
        sql: String,
        parameters: Vec<Value>,
    ) -> Result<Vec<Value>, DatabaseError> {
        let (tx, rx) = mpsc::channel();
        self.tx
            .send(Request::Query(sql, parameters, tx))
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        tauri::async_runtime::spawn_blocking(move || rx.recv())
            .await
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }
}

fn extract_storage_version(tags: &str) -> Option<&str> {
    let offset = tags.find("storage_version")?;
    let remainder = &tags[offset + "storage_version".len()..];
    let start = remainder.find('v')?;
    let version = &remainder[start..];
    let len = version
        .bytes()
        .take_while(|byte| byte.is_ascii_digit() || matches!(byte, b'v' | b'.' | b'+'))
        .count();
    (len > 1).then_some(&version[..len])
}

fn dictionary_path(resource: Option<&Path>) -> Result<PathBuf, String> {
    let path = var_os("ZIPEEK_NATIVE_DICTIONARY")
        .map(PathBuf::from)
        .or_else(|| {
            resource
                .filter(|path| path.is_file())
                .map(Path::to_path_buf)
        })
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries/dictionary/hanzi.duckdb")
        });
    if !path.is_file() {
        return Err(format!(
            "Native dictionary missing: {}. Run cargo make desktop-sidecars after installing the dictionary",
            path.display()
        ));
    }
    Ok(path)
}

struct NativeConnections {
    dictionary: Connection,
    personal: Option<Connection>,
    dictionary_writable: bool,
    dictionary_lock: Option<File>,
    dictionary_notice: Option<String>,
}

fn worker(rx: mpsc::Receiver<Request>, resource: Option<PathBuf>, personal: Option<PathBuf>) {
    let mut connections: Option<NativeConnections> = None;
    for request in rx {
        match request {
            #[cfg(debug_assertions)]
            Request::Refinement(request, reply) => {
                let result = connections.as_ref().ok_or(RefinementError::Unavailable).and_then(|connections| {
                    if !connections.dictionary_writable {
                        if matches!(request,RefinementRequest::Status) {
                            return serde_json::to_value(zipeek_db::refinement::QueueStatus { available: false, notice: connections.dictionary_notice.clone(), ..Default::default() }).map_err(|error| RefinementError::Database(error.to_string()));
                        }
                        return Err(RefinementError::Unavailable);
                    }
                    if matches!(request, RefinementRequest::Initialize | RefinementRequest::Prepare) {
                        use zipeek_db::dictionary::DictionarySchema;
                        for sql in [DictionarySchema::structure_query(), DictionarySchema::version_query()] {
                            let rows = execute_json(&connections.dictionary, &sql, &[]).map_err(RefinementError::Database)?;
                            let mismatches = rows.first().and_then(|row| row["mismatches"].as_u64())
                                .and_then(|count| u32::try_from(count).ok()).ok_or_else(|| RefinementError::Database("Invalid dictionary schema result".into()))?;
                            DictionarySchema::validate(mismatches).map_err(|error| RefinementError::Database(error.to_string()))?;
                        }
                    }
                    zipeek_db::native::refinement::handle(&connections.dictionary,request)
                });
                let _ = reply.send(result);
            }
            Request::Open(reply) => {
                let result = (|| {
                    if connections.as_ref().is_some_and(|existing| !existing.dictionary_writable && !operational::contract_valid(&existing.dictionary)) {
                        connections = None;
                    }
                    if connections.is_none() {
                        let dictionary = operational::open(&dictionary_path(resource.as_deref())?)?;
                        let personal = personal
                            .as_deref()
                            .map(open_personal_connection)
                            .transpose()?;
                        connections = Some(NativeConnections {
                            dictionary: dictionary.connection,
                            personal,
                            dictionary_writable: dictionary.writable,
                            dictionary_lock: dictionary.lock,
                            dictionary_notice: dictionary.notice,
                        });
                    }
                    let dictionary = &connections
                        .as_ref()
                        .expect("connections initialized")
                        .dictionary;
                    let mut rows = execute_json(
                        dictionary,
                        "SELECT version() AS engine, CAST(count(*) AS INTEGER) AS row_count FROM lexical_entries",
                        &[],
                    )?;
                    let metadata = rows.pop().ok_or("Dictionary metadata is missing")?;
                    let version_rows = execute_json(
                        dictionary,
                        "SELECT CAST(tags AS VARCHAR) AS tags FROM duckdb_databases() WHERE database_name = current_database()",
                        &[],
                    )?;
                    let actual_tags = version_rows
                        .first()
                        .and_then(|row| row["tags"].as_str())
                        .unwrap_or("");
                    let storage_version = extract_storage_version(actual_tags)
                        .ok_or("DuckDB did not report an actual dictionary storage version")?;
                    Ok(DatabaseInfo {
                        engine: metadata["engine"]
                            .as_str()
                            .ok_or("DuckDB version is invalid")?
                            .to_owned(),
                        native_engine: metadata["engine"]
                            .as_str()
                            .ok_or("DuckDB version is invalid")?
                            .to_owned(),
                        storage_compatibility: storage_version.to_owned(),
                        row_count: metadata["row_count"]
                            .as_u64()
                            .ok_or("Dictionary row count is invalid")?
                            as u32,
                    })
                })();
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
                let result = personal_connection(connections.as_ref()).and_then(|connection| {
                    NativeLearningRepository::new(connection)
                        .replace_word_sets(change)
                        .map_err(|error| error.to_string())?;
                    connection
                        .execute("CHECKPOINT personal", Parameters::None)
                        .map_err(|error| error.to_string())?;
                    Ok(())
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

fn export_learning_snapshot(connection: &Connection, path: &Path) -> Result<Vec<u8>, String> {
    connection
        .execute("CHECKPOINT personal", Parameters::None)
        .map_err(|error| error.to_string())?;
    let size = metadata(path).map_err(|error| error.to_string())?.len();
    validate_learning_snapshot_size(size)?;
    let bytes = std::fs::read(path).map_err(|error| error.to_string())?;
    if bytes.len() as u64 != size {
        return Err("Personal database changed during snapshot".into());
    }
    Ok(bytes)
}

fn personal_connection(connections: Option<&NativeConnections>) -> Result<&Connection, String> {
    connections
        .ok_or("Open native database before accessing history")?
        .personal
        .as_ref()
        .ok_or_else(|| "Native personal storage is unavailable".to_owned())
}

fn memory_connection() -> Result<Connection, String> {
    let environment = Environment::new().map_err(|error| error.to_string())?;
    let database = environment
        .open(StorageLocation::InMemory)
        .map_err(|error| error.to_string())?;
    database.connect().map_err(|error| error.to_string())
}

fn open_dictionary_connection(path: &Path, writable: bool) -> Result<Connection, String> {
    let connection = memory_connection()?;
    let escaped = path.to_string_lossy().replace('\'', "''");
    connection
        .execute(
            &format!("ATTACH '{escaped}' AS dictionary {}", if writable { "" } else { "(READ_ONLY)" }),
            Parameters::None,
        )
        .map_err(|error| error.to_string())?;
    connection
        .execute("USE dictionary", Parameters::None)
        .map_err(|error| error.to_string())?;
    connection
        .execute("SET enable_external_access = false", Parameters::None)
        .map_err(|error| error.to_string())?;
    Ok(connection)
}

fn open_personal_connection(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let connection = memory_connection()?;
    let escaped = path.to_string_lossy().replace('\'', "''");
    connection
        .execute(&format!("ATTACH '{escaped}' AS personal"), Parameters::None)
        .map_err(|error| error.to_string())?;
    connection
        .execute("USE personal", Parameters::None)
        .map_err(|error| error.to_string())?;
    for statement in schema::INITIALIZE
        .split(';')
        .filter(|sql| !sql.trim().is_empty())
    {
        connection
            .execute(statement, Parameters::None)
            .map_err(|error| error.to_string())?;
    }
    Ok(connection)
}

fn commit_history(connection: &Connection, id: &str, evidence: &str) -> Result<(), String> {
    NativeLearningRepository::new(connection)
        .record(id, evidence)
        .map_err(|error| error.to_string())
}

fn sql_literal(value: &Value) -> Result<String, String> {
    Ok(match value {
        Value::Null => "NULL".into(),
        Value::Bool(value) => (if *value { "TRUE" } else { "FALSE" }).into(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => format!("'{}'", value.replace('\'', "''")),
        _ => return Err("Dictionary parameter must be a scalar".into()),
    })
}

fn bind_parameters(sql: &str, parameters: &[Value]) -> Result<String, String> {
    let mut output = String::with_capacity(sql.len());
    let mut quoted = false;
    let mut chars = sql.chars().peekable();
    let mut index = 0;
    while let Some(ch) = chars.next() {
        if ch == '\'' {
            output.push(ch);
            if quoted && chars.peek() == Some(&'\'') {
                output.push(chars.next().expect("quoted escape"));
            } else {
                quoted = !quoted;
            }
        } else if ch == '?' && !quoted {
            let value = parameters
                .get(index)
                .ok_or("Not enough dictionary query parameters")?;
            output.push_str(&sql_literal(value)?);
            index += 1;
        } else {
            output.push(ch);
        }
    }
    if quoted || index != parameters.len() {
        return Err("Invalid dictionary SQL or parameter count".into());
    }
    Ok(output)
}

fn semicolons_are_literal(sql: &str) -> bool {
    if !sql.contains(';') {
        return true;
    }
    let mut quote = None;
    let mut chars = sql.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(delimiter) = quote {
            if ch == '\\' {
                return false;
            }
            if ch == delimiter {
                if chars.peek() == Some(&delimiter) {
                    chars.next();
                } else {
                    quote = None;
                }
            } else if ch == ';' && delimiter != '\'' {
                return false;
            }
        } else {
            match ch {
                '\'' | '"' => quote = Some(ch),
                ';' | '$' | '\\' => return false,
                '-' if chars.peek() == Some(&'-') => return false,
                '/' if chars.peek() == Some(&'*') => return false,
                _ => {}
            }
        }
    }
    quote.is_none()
}

fn read_only_query(sql: &str) -> Result<(), String> {
    let sql = sql.trim();
    let lower = sql.to_ascii_lowercase();
    if !(lower.starts_with("select ")
        || lower.starts_with("select\n")
        || lower.starts_with("with ")
        || lower.starts_with("with\n"))
        || !semicolons_are_literal(sql)
        || lower.contains("read_csv")
        || lower.contains("read_parquet")
        || lower.contains("read_text")
        || lower.contains("read_json")
        || lower.contains("httpfs")
        || lower.contains("pragma_") && !lower.contains("pragma_database_size()")
    {
        return Err("Only read-only dictionary SELECT queries are accepted".into());
    }
    Ok(())
}

fn checkpoint_personal(connection: &Connection) -> Result<(), String> {
    connection
        .execute("CHECKPOINT", Parameters::None)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

fn execute_json(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
) -> Result<Vec<Value>, String> {
    read_only_query(sql)?;
    let bound = bind_parameters(sql, parameters)?;
    if sql.contains(';') && !semicolons_are_literal(&bound) {
        return Err("Only read-only dictionary SELECT queries are accepted".into());
    }
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({bound}) AS row_value");
    let mut result = connection
        .query(&query, Parameters::None)
        .map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let vector = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let reader = vector.reader().map_err(|error| error.to_string())?;
        for item in reader.iter() {
            let json = item.ok_or("Null dictionary JSON row")?;
            rows.push(serde_json::from_str(json).map_err(|error| error.to_string())?);
            if rows.len() > 25_000 {
                return Err("Dictionary result exceeded 25,000 rows".into());
            }
        }
    }
    Ok(rows)
}

fn export_query_file(
    connection: &Connection,
    request: QueryFileRequest,
    file: File,
) -> Result<(), String> {
    let statement = request.statement().map_err(|error| error.to_string())?;
    read_only_query(statement)?;
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({statement}) AS row_value");
    let mut result = connection
        .query(&query, Parameters::None)
        .map_err(|error| error.to_string())?;
    let mut writer = QueryExportWriter::new(
        BufWriter::new(file),
        request.format,
        request.columns,
        MAX_NATIVE_QUERY_EXPORT_BYTES,
    )
    .map_err(|error| error.to_string())?;
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let vector = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let reader = vector.reader().map_err(|error| error.to_string())?;
        for item in reader.iter() {
            let json = item.ok_or("Null dictionary JSON row")?;
            let row = serde_json::from_str(json).map_err(|error| error.to_string())?;
            writer.write_row(&row).map_err(|error| error.to_string())?;
        }
    }
    let writer = writer.finish().map_err(|error| error.to_string())?;
    writer
        .get_ref()
        .sync_all()
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env::temp_dir;
    use std::fs::remove_file;
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;
    #[test]
    fn parses_actual_dictionary_storage_tags() {
        assert_eq!(
            extract_storage_version("{storage_version=v2.0.0+}"),
            Some("v2.0.0+")
        );
        assert_eq!(
            extract_storage_version("{'storage_version': 'v2.0.0+'}"),
            Some("v2.0.0+")
        );
        assert_eq!(extract_storage_version("{}"), None);
    }

    #[test]
    fn parameters_escape_quotes_and_reject_mismatch() {
        assert_eq!(
            bind_parameters(
                "SELECT * FROM lexical_entries WHERE simplified = ?",
                &[Value::String("a'b".into())]
            )
            .unwrap(),
            "SELECT * FROM lexical_entries WHERE simplified = 'a''b'"
        );
        assert!(bind_parameters("SELECT ?", &[]).is_err());
        assert!(bind_parameters("SELECT 1", &[Value::Null]).is_err());
    }
    #[test]
    fn json_rows_round_trip_through_native_duckdb() {
        let environment = Environment::new().unwrap();
        let database = environment.open(StorageLocation::InMemory).unwrap();
        let connection = database.connect().unwrap();
        let rows = execute_json(
            &connection,
            "SELECT ? AS simplified, 42 AS id, NULL::VARCHAR AS english",
            &[Value::String("学习".into())],
        )
        .unwrap();
        assert_eq!(
            rows,
            vec![serde_json::json!({"simplified":"学习", "id":42, "english":null})]
        );
    }

    #[test]
    fn updater_checkpoint_flushes_personal_data_without_bypassing_dictionary_query_guards() {
        let path = temp_dir().join(format!(
            "zipeek-updater-checkpoint-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let personal = open_personal_connection(&path).unwrap();
            personal
                .execute(
                    "CREATE TABLE checkpoint_probe(value VARCHAR)",
                    Parameters::None,
                )
                .unwrap();
            personal
                .execute(
                    "INSERT INTO checkpoint_probe VALUES ('saved')",
                    Parameters::None,
                )
                .unwrap();
            assert!(execute_json(&personal, "CHECKPOINT", &[]).is_err());
            checkpoint_personal(&personal).unwrap();
        }
        {
            let personal = open_personal_connection(&path).unwrap();
            assert_eq!(
                execute_json(&personal, "SELECT value FROM checkpoint_probe", &[]).unwrap(),
                vec![serde_json::json!({"value":"saved"})]
            );
        }
        remove_file(path).unwrap();
    }

    #[test]
    fn dictionary_query_connection_cannot_access_personal_history() {
        let dictionary = memory_connection().expect("dictionary connection");
        let personal = memory_connection().expect("personal connection");
        personal
            .execute(
                "CREATE TABLE practice_sessions (session_id VARCHAR, evidence_json VARCHAR)",
                Parameters::None,
            )
            .expect("personal table");
        personal
            .execute(
                "INSERT INTO practice_sessions VALUES ('private', 'evidence')",
                Parameters::None,
            )
            .expect("private entry");
        assert!(execute_json(&dictionary, "SELECT * FROM practice_sessions", &[],).is_err());
        assert!(
            execute_json(&dictionary, "SELECT * FROM personal.practice_sessions", &[],).is_err()
        );
        let rows = execute_json(&personal, "SELECT session_id FROM practice_sessions", &[])
            .expect("personal query");
        assert_eq!(rows, vec![serde_json::json!({"session_id": "private"})]);
    }

    #[test]
    fn personal_history_database_survives_close_and_reopen() {
        let filename = format!(
            "zipeek-native-test-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time")
                .as_nanos(),
        );
        let path = temp_dir().join(filename);
        {
            let personal = open_personal_connection(&path).expect("create personal database");
            personal
                .execute(
                    "INSERT INTO personal.practice_sessions VALUES ('test-session', 'persisted')",
                    Parameters::None,
                )
                .expect("store test session");
        }
        {
            let personal = open_personal_connection(&path).expect("reopen personal database");
            let rows = execute_json(
                &personal,
                "SELECT evidence_json FROM personal.practice_sessions WHERE session_id = 'test-session'",
                &[],
            ).expect("read persisted session");
            assert_eq!(
                rows,
                vec![serde_json::json!({"evidence_json": "persisted"})]
            );
        }
        remove_file(path).expect("remove temporary personal database");
    }

    #[test]
    fn learning_snapshot_and_selective_reset_keep_study_collections() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = temp_dir().join(format!("zipeek-learning-{}-{stamp}.duckdb", id()));
        let snapshot = path.with_extension("snapshot.duckdb");
        {
            let connection = open_personal_connection(&path).unwrap();
            for sql in [
                "INSERT INTO learning_events VALUES ('collection', 'study_set', NULL, 1, DATE '2026-01-01', 'test', NULL, '{}', '{}')",
                "INSERT INTO learning_study_sets VALUES ('collection', 'set-1', 'Test', 'hanzi', 1, '[]')",
                "INSERT INTO learning_events VALUES ('activity', 'practice', NULL, 2, DATE '2026-01-01', 'test', NULL, '{}', '{}')",
            ] {
                connection.execute(sql, Parameters::None).unwrap();
            }
            std::fs::write(
                &snapshot,
                export_learning_snapshot(&connection, &path).unwrap(),
            )
            .unwrap();
            NativeLearningRepository::new(&connection)
                .erase_progress()
                .unwrap();
            assert_eq!(
                execute_json(&connection, "SELECT event_id FROM learning_events", &[]).unwrap(),
                vec![serde_json::json!({"event_id": "collection"})]
            );
            assert_eq!(
                execute_json(&connection, "SELECT set_id FROM learning_study_sets", &[]).unwrap(),
                vec![serde_json::json!({"set_id": "set-1"})]
            );
        }
        {
            let backup = open_personal_connection(&snapshot).unwrap();
            assert_eq!(
                execute_json(
                    &backup,
                    "SELECT event_id FROM learning_events ORDER BY event_id",
                    &[]
                )
                .unwrap(),
                vec![
                    serde_json::json!({"event_id": "activity"}),
                    serde_json::json!({"event_id": "collection"})
                ]
            );
        }
        remove_file(path).unwrap();
        remove_file(snapshot).unwrap();
    }

    #[test]
    fn rejects_non_select_sql() {
        assert!(read_only_query("DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT 1; DROP TABLE lexical_entries").is_err());
        assert!(read_only_query("SELECT * FROM read_csv('/secret')").is_err());
        assert!(read_only_query("SELECT * FROM lexical_entries LIMIT 10").is_ok());
        assert!(read_only_query("SELECT '; ' AS separator").is_ok());
        assert!(read_only_query("SELECT 'it''s; safe' AS value").is_ok());
        assert!(read_only_query("SELECT '; ' AS separator; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT 1 -- '; ' \n; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT $$';'$$; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query(r"SELECT E'escaped\';' AS value").is_err());
        assert!(read_only_query("SELECT 'unterminated;").is_err());
        assert!(read_only_query("SELECT ';' FROM read_csv('/secret')").is_err());
    }

    #[test]
    fn lexical_gloss_separator_survives_native_json_query() {
        let connection = memory_connection().unwrap();
        let rows = execute_json(
            &connection,
            "SELECT string_agg(gloss, '; ' ORDER BY ordinal) AS definition FROM (VALUES (1, 'first'), (2, 'second')) AS g(ordinal, gloss)",
            &[],
        ).unwrap();
        assert_eq!(
            rows,
            vec![serde_json::json!({"definition": "first; second"})]
        );
    }
}

#[cfg(test)]
mod ipc_error_tests {
    use super::*;

    #[test]
    fn database_errors_serialize_as_structured_rejections() {
        assert_eq!(
            serde_json::to_value(DatabaseError::WorkerUnavailable).expect("serialize"),
            serde_json::json!({"kind": "worker_unavailable"}),
        );
        assert_eq!(
            serde_json::to_value(DatabaseError::Operation("invalid query".into()))
                .expect("serialize"),
            serde_json::json!({"kind": "operation", "details": "invalid query"}),
        );
    }
}
