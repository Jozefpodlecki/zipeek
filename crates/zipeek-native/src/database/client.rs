use super::lifecycle::*;
use super::schema_validation::SchemaValidation;
use super::storage;
use super::worker::*;
use super::*;
use serde_json::Value;
use std::{fs::File, path::PathBuf, sync::Arc, thread, time::Instant};
use tokio::sync::{mpsc, oneshot};
use zipeek_db::acquisition::AcquisitionOperation;
use zipeek_db::acquisition::MaterialAcquisition;
use zipeek_db::contracts::*;
use zipeek_db::learning::material_progress::MaterialProgressRefresh;
use zipeek_db::learning::retention::HistoryPruneRequest;
use zipeek_db::learning::{analysis::AnalysisCheckpoint, queries::LearningQuery};
use zipeek_db::query_export::QueryFileRequest;
#[cfg(all(feature = "refinement", debug_assertions))]
use zipeek_db::refinement::*;
use zipeek_db::sentence_bank::*;
use zipeek_db::word_sets::*;

#[derive(Clone)]
pub struct NativeDatabase {
    tx: mpsc::Sender<Request>,
    personal_path: Option<PathBuf>,
    search_scopes: Arc<DictionarySearchScopes>,
    search_deadlines: QueryDeadlines,
}

impl NativeDatabase {
    #[cfg(all(test, feature = "refinement", debug_assertions))]
    pub(crate) fn refinement_fixture(
        seed: impl FnOnce(&zipeek_db::native::Connection) + Send + 'static,
    ) -> Self {
        let (tx, mut rx) = mpsc::channel(64);
        thread::spawn(move || {
            let connection = super::connections::memory_connection(None).unwrap();
            seed(&connection);
            while let Some(request) = rx.blocking_recv() {
                if let Request::Refinement(request, reply) = request {
                    let result =
                        zipeek_db::native::refinement::RefinementRepository::new(&connection)
                            .handle(request)
                            .map_err(RefinementError::from);
                    let _ = reply.send(result);
                } else {
                    panic!("Unexpected non-refinement fixture request");
                }
            }
        });
        Self {
            tx,
            personal_path: None,
            search_scopes: Arc::new(DictionarySearchScopes::default()),
            search_deadlines: QueryDeadlines::from_environment().unwrap(),
        }
    }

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

    #[cfg(all(feature = "refinement", debug_assertions))]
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
    pub async fn remove_dictionary_wal(&self) -> Result<String, DatabaseError> {
        self.request(Request::RemoveDictionaryWal).await
    }

    pub async fn checkpoint(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::Checkpoint(false, tx)).await
    }
    pub async fn close(&self) -> Result<(), DatabaseError> {
        self.request(|tx| Request::Checkpoint(true, tx)).await
    }

    pub fn personal_storage_info(&self) -> Result<DatabaseStorageInfo, DatabaseError> {
        let path = self.personal_path.as_ref().ok_or_else(|| {
            DatabaseError::Operation("Native personal database directory unavailable".into())
        })?;
        storage::inspect(path, true)
    }

    pub fn reveal_personal_storage(&self) -> Result<(), DatabaseError> {
        let path = self.personal_path.as_ref().ok_or_else(|| {
            DatabaseError::Operation("Native personal database directory unavailable".into())
        })?;
        storage::reveal(path)
    }

    pub async fn dictionary_storage_info(&self) -> Result<DatabaseStorageInfo, DatabaseError> {
        self.request(Request::DictionaryStorageInfo).await
    }

    pub async fn reveal_dictionary_storage(&self) -> Result<(), DatabaseError> {
        self.request(Request::DictionaryStorageReveal).await
    }

    pub fn new(paths: DatabasePaths) -> Result<Self, DatabaseError> {
        if matches!(&paths.dictionary, DictionarySource::AppPrivate(_))
            && paths.access != DictionaryAccess::ReadOnly
        {
            return Err(DatabaseError::Operation(
                "App-private dictionary must be read-only".into(),
            ));
        }
        let search_deadlines = QueryDeadlines::from_environment()?;
        let schema_validation = SchemaValidation::from_environment()?;
        let personal_path = paths.personal.clone();
        let (tx, rx) = mpsc::channel(64);
        thread::Builder::new()
            .name("zipeek-native-duckdb".into())
            .spawn(move || worker(rx, paths, schema_validation))
            .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?;
        Ok(Self {
            tx,
            personal_path,
            search_scopes: Arc::new(DictionarySearchScopes::default()),
            search_deadlines,
        })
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

    #[cfg(all(feature = "refinement", debug_assertions))]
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
        refresh: MaterialProgressRefresh,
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

    pub async fn prune_history(
        &self,
        request: HistoryPruneRequest,
    ) -> Result<usize, DatabaseError> {
        self.request(|tx| Request::PruneHistory(request, tx)).await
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
        operation: AcquisitionOperation,
    ) -> Result<Vec<MaterialAcquisition>, DatabaseError> {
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
    ) -> Result<SentenceBankResponse, DatabaseError> {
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
        let queued_at = Instant::now();
        self.request(|tx| Request::Query(sql, parameters, queued_at, tx))
            .await
    }

    pub fn cancel_dictionary_query(
        &self,
        identity: &DictionaryRequestIdentity,
    ) -> Result<(), DatabaseError> {
        self.search_scopes.cancel(identity)
    }

    pub async fn interactive_query(
        &self,
        sql: String,
        parameters: Vec<Value>,
        identity: DictionaryRequestIdentity,
    ) -> Result<Vec<Value>, DatabaseError> {
        let operation = self.search_scopes.subscribe(&identity)?;
        let control = QueryControl::new(identity, operation, self.search_deadlines);
        let _wait = QueryWaitGuard::new(control.clone());
        control.check()?;
        // The supervisor must outlive an abandoned IPC future until the worker releases
        // the interrupt lease. It does not own a database connection.
        drop(tokio::spawn(control.clone().supervise()));
        let (reply, receiver) = oneshot::channel();
        let request = Request::InteractiveQuery(sql, parameters, control.clone(), reply);
        tokio::select! {
            biased;
            reason = control.wait_stopped() => return Err(reason.into()),
            sent = self.tx.send(request) => {
                sent.map_err(|_| DatabaseError::WorkerUnavailable)?;
            }
        }
        tokio::select! {
            biased;
            result = receiver => result.map_err(|_| DatabaseError::WorkerUnavailable)?,
            reason = control.wait_stopped() => Err(reason.into()),
        }
    }
}
