use serde::{Deserialize, Serialize};
use zipeek_db::refinement::{EnqueueRequest, EnqueueResult, HistoryRequest, RefinementHistory, RefinementStatus, WorkerConfig, WorkerStatus};
use crate::{AppServices, ServiceError};

#[derive(Clone)]
pub struct RefinementService(pub AppServices);

#[derive(Serialize)]
struct StartArguments { config: WorkerConfig }

#[derive(Serialize)]
struct RequestArguments<T> { request: T }

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SourceStatus {
    pub kaikki: KaikkiStatus,
    pub baidu_mode: BaiduMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaiduMode { Disabled, CacheOnly, RemoteEphemeral, RemoteCached }

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum KaikkiStatus {
    Unavailable,
    Unindexed { source_bytes: u64 },
    Indexing { bytes_indexed: u64, source_bytes: Option<u64> },
    Ready { manifest: IndexSummary },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IndexSummary {
    pub records: u64,
    pub pointers: u64,
    pub index_bytes: u64,
}

impl RefinementService {
    pub async fn start(&self, config: WorkerConfig) -> Result<WorkerStatus, ServiceError> {
        Ok(self.0.native()?.invoke("refinement_start", &StartArguments { config }).await?)
    }
    pub async fn stop(&self) -> Result<WorkerStatus, ServiceError> {
        Ok(self.0.native()?.invoke("refinement_stop", &()).await?)
    }
    pub async fn status(&self) -> Result<RefinementStatus, ServiceError> {
        Ok(self.0.native()?.invoke("refinement_status", &()).await?)
    }
    pub async fn enqueue(&self, entry_id: u32) -> Result<EnqueueResult, ServiceError> {
        Ok(self.0.native()?.invoke("refinement_enqueue", &RequestArguments { request: EnqueueRequest { entry_id } }).await?)
    }
    pub async fn history(&self, request: HistoryRequest) -> Result<RefinementHistory, ServiceError> {
        Ok(self.0.native()?.invoke("refinement_history", &RequestArguments { request }).await?)
    }
    pub async fn sources(&self) -> Result<SourceStatus, ServiceError> {
        Ok(self.0.native()?.invoke("lexical_sources_status", &()).await?)
    }
    pub async fn prepare_kaikki(&self) -> Result<IndexSummary, ServiceError> {
        Ok(self.0.native()?.invoke("lexical_sources_prepare_kaikki", &()).await?)
    }
}
