use super::{
    DatabaseError,
    worker::{Request, worker},
};
use serde::Serialize;
use serde_json::Value;
use std::{
    fs::{File, metadata},
    io::ErrorKind,
    path::PathBuf,
    process::Command,
    thread,
};
use tauri::{Manager, Runtime};
use tokio::sync::{mpsc, oneshot};
use zipeek_db::contracts::{DatabaseInfo, HistoryRow};
use zipeek_db::learning::{analysis::AnalysisCheckpoint, queries::LearningQuery};
use zipeek_db::query_export::QueryFileRequest;
#[cfg(debug_assertions)]
use zipeek_db::refinement::{RefinementError, RefinementRequest};
use zipeek_db::sentence_bank::{SentenceBankMutation, SentenceBankQuery, SentenceBankResponse};
use zipeek_db::word_sets::{ReplaceWordSets, UserWordSet};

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
    async fn request<T>(
        &self,
        make: impl FnOnce(oneshot::Sender<Result<T, String>>) -> Request,
    ) -> Result<T, DatabaseError> {
        let (sender, receiver) = oneshot::channel();
        self.tx
            .send(make(sender))
            .await
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        receiver
            .await
            .map_err(|_| DatabaseError::WorkerUnavailable)?
            .map_err(DatabaseError::Operation)
    }

    #[cfg(debug_assertions)]
    pub(super) async fn refinement(
        &self,
        request: RefinementRequest,
    ) -> Result<Value, RefinementError> {
        let (sender, receiver) = oneshot::channel();
        self.tx
            .send(Request::Refinement(request, sender))
            .await
            .map_err(|_| RefinementError::Unavailable)?;
        receiver.await.map_err(|_| RefinementError::Unavailable)?
    }
    pub async fn checkpoint(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::Checkpoint(tx)).await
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
    pub fn new<R: Runtime>(app: &tauri::AppHandle<R>) -> Result<Self, DatabaseError> {
        let resource = app
            .path()
            .resolve(
                "dictionary/hanzi.duckdb",
                tauri::path::BaseDirectory::Resource,
            )
            .ok();
        let extension = app
            .path()
            .resolve(
                "extensions/fts.duckdb_extension",
                tauri::path::BaseDirectory::Resource,
            )
            .ok();
        let personal = app
            .path()
            .app_local_data_dir()
            .ok()
            .map(|dir| dir.join("zipeek-personal.duckdb"));
        let personal_path = personal.clone();
        let (tx, rx) = mpsc::channel(64);
        thread::Builder::new()
            .name("zipeek-native-duckdb".into())
            .spawn(move || worker(rx, resource, personal, extension))
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?;
        Ok(Self { tx, personal_path })
    }

    pub async fn open(&self) -> Result<DatabaseInfo, DatabaseError> {
        let (sender, receiver) = oneshot::channel();
        self.tx
            .send(Request::Open(sender))
            .await
            .map_err(|_| DatabaseError::WorkerUnavailable)?;
        receiver
            .await
            .map_err(|_| DatabaseError::WorkerUnavailable)?
    }

    #[cfg(debug_assertions)]
    pub async fn rebuild_fts(&self) -> Result<(), DatabaseError> {
        self.request(Request::RebuildFts).await
    }

    pub async fn import_simulation_batch(
        &self,
        rows: Vec<HistoryRow>,
    ) -> Result<(), DatabaseError> {
        self.request(|tx| Request::ImportSimulationBatch(rows, tx))
            .await
    }

    pub async fn commit_history(
        &self,
        session_id: String,
        evidence: String,
    ) -> Result<(), DatabaseError> {
        self.request(|tx| Request::CommitHistory(session_id, evidence, tx))
            .await
    }

    pub async fn history_rows(&self) -> Result<Vec<HistoryRow>, DatabaseError> {
        self.request(|tx| Request::ReadHistory(tx)).await
    }

    pub async fn learning_query(&self, query: LearningQuery) -> Result<Vec<Value>, DatabaseError> {
        self.request(|tx| Request::LearningQuery(query, tx)).await
    }

    pub async fn refresh_material_progress(
        &self,
        refresh: zipeek_db::learning::material_progress::MaterialProgressRefresh,
    ) -> Result<bool, DatabaseError> {
        self.request(|tx| Request::RefreshMaterialProgress(refresh, tx))
            .await
    }

    pub async fn save_analysis_checkpoints(
        &self,
        checkpoints: Vec<AnalysisCheckpoint>,
    ) -> Result<(), DatabaseError> {
        self.request(|tx| Request::SaveAnalysisCheckpoints(checkpoints, tx))
            .await
    }

    pub async fn reset_personal_data(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::ResetPersonal(tx)).await
    }

    pub async fn erase_history(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::EraseHistory(tx)).await
    }

    pub async fn erase_learning_progress(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::EraseLearningProgress(tx)).await
    }

    pub async fn export_learning_database(&self) -> Result<Vec<u8>, DatabaseError> {
        self.request(|tx| Request::ExportLearningDatabase(tx)).await
    }

    pub async fn read_word_sets(&self) -> Result<Option<Vec<UserWordSet>>, DatabaseError> {
        self.request(|tx| Request::ReadWordSets(tx)).await
    }

    pub async fn replace_word_sets(&self, change: ReplaceWordSets) -> Result<(), DatabaseError> {
        self.request(|tx| Request::ReplaceWordSets(change, tx))
            .await
    }

    pub async fn material_acquisitions(
        &self,
        operation: zipeek_db::acquisition::AcquisitionOperation,
    ) -> Result<Vec<zipeek_db::acquisition::MaterialAcquisition>, DatabaseError> {
        self.request(|tx| Request::MaterialAcquisitions(operation, tx))
            .await
    }

    pub async fn sentence_bank_query(
        &self,
        query: SentenceBankQuery,
    ) -> Result<SentenceBankResponse, DatabaseError> {
        self.request(|tx| Request::SentenceBankQuery(query, tx))
            .await
    }

    pub async fn sentence_bank_mutate(
        &self,
        change: SentenceBankMutation,
    ) -> Result<(), DatabaseError> {
        self.request(|tx| Request::SentenceBankMutate(change, tx))
            .await
    }

    pub async fn export_query(
        &self,
        request: QueryFileRequest,
        file: File,
    ) -> Result<(), DatabaseError> {
        self.request(|tx| Request::ExportQuery(request, file, tx))
            .await
    }

    pub async fn query(
        &self,
        sql: String,
        parameters: Vec<Value>,
    ) -> Result<Vec<Value>, DatabaseError> {
        self.request(|tx| Request::Query(sql, parameters, tx)).await
    }
}
