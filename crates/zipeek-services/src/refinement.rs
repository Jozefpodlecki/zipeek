mod lookup_failure;

pub use lookup_failure::{LookupFailure, LookupFailureKind};

use crate::{AppServices, ServiceError};
use serde::{Deserialize, Serialize};
use zipeek_db::refinement::{
    EnqueueRequest, EnqueueResult, HistoryRequest, RefinementHistory, RefinementStatus,
    WorkerConfig, WorkerStatus,
};

#[derive(Clone)]
pub struct RefinementService(pub AppServices);

#[derive(Serialize)]
struct StartArguments {
    config: WorkerConfig,
}

#[derive(Serialize)]
struct RequestArguments<T> {
    request: T,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SourceStatus {
    pub kaikki: KaikkiStatus,
    pub baidu_mode: BaiduMode,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BaiduMode {
    Disabled,
    CacheOnly,
    RemoteEphemeral,
    RemoteCached,
}

impl BaiduMode {
    pub fn remote_enabled(self) -> bool {
        matches!(self, Self::RemoteEphemeral | Self::RemoteCached)
    }

    pub fn cache_enabled(self) -> bool {
        matches!(self, Self::CacheOnly | Self::RemoteCached)
    }

    pub fn with_remote(self, enabled: bool) -> Self {
        Self::from_options(enabled, self.cache_enabled())
    }

    pub fn with_cache(self, enabled: bool) -> Self {
        Self::from_options(self.remote_enabled(), enabled)
    }

    fn from_options(remote: bool, cache: bool) -> Self {
        match (remote, cache) {
            (true, true) => Self::RemoteCached,
            (true, false) => Self::RemoteEphemeral,
            (false, true) => Self::CacheOnly,
            (false, false) => Self::Disabled,
        }
    }
}

#[derive(Serialize)]
struct BaiduModeArguments {
    mode: BaiduMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum KaikkiStatus {
    Unavailable,
    Failed {
        error: String,
    },
    Unindexed {
        source_bytes: u64,
    },
    Indexing {
        bytes_indexed: u64,
        source_bytes: Option<u64>,
    },
    Ready {
        manifest: IndexSummary,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct IndexSummary {
    pub records: u64,
    pub pointers: u64,
    pub index_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceProvider {
    Kaikki,
    BaiduHanyu,
}

#[derive(Serialize)]
struct LookupRequest {
    provider: EvidenceProvider,
    query: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvidenceOrigin {
    LocalIndex,
    Cache,
    Remote,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EvidenceLookup {
    pub provider: EvidenceProvider,
    pub query: String,
    pub origin: EvidenceOrigin,
    pub entries: Vec<EvidencePreview>,
    pub truncated: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EvidencePreview {
    pub word: String,
    pub pinyin: Option<String>,
    pub definition_zh: Option<String>,
    #[serde(default)]
    pub readings: Vec<EvidenceReadingPreview>,
    #[serde(default)]
    pub senses: Vec<EvidenceSensePreview>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EvidenceReadingPreview {
    pub pinyin: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct EvidenceSensePreview {
    pub glosses: Vec<String>,
}

impl RefinementService {
    pub async fn start(&self, config: WorkerConfig) -> Result<WorkerStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_start", &StartArguments { config })
            .await?)
    }
    pub async fn stop(&self) -> Result<WorkerStatus, ServiceError> {
        Ok(self.0.desktop_native()?.invoke("refinement_stop", &()).await?)
    }
    pub async fn worker_status(&self) -> Result<WorkerStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_worker_status", &())
            .await?)
    }
    pub async fn status(&self) -> Result<RefinementStatus, ServiceError> {
        Ok(self.0.desktop_native()?.invoke("refinement_status", &()).await?)
    }
    pub async fn enqueue(&self, entry_id: u32) -> Result<EnqueueResult, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke(
                "refinement_enqueue",
                &RequestArguments {
                    request: EnqueueRequest { entry_id },
                },
            )
            .await?)
    }
    pub async fn history(
        &self,
        request: HistoryRequest,
    ) -> Result<RefinementHistory, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_history", &RequestArguments { request })
            .await?)
    }
    pub async fn sources(&self) -> Result<SourceStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("lexical_sources_status", &())
            .await?)
    }
    pub async fn set_baidu_mode(&self, mode: BaiduMode) -> Result<BaiduMode, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke(
                "lexical_sources_set_baidu_mode",
                &BaiduModeArguments { mode },
            )
            .await?)
    }
    pub async fn lookup_source(
        &self,
        provider: EvidenceProvider,
        query: String,
    ) -> Result<EvidenceLookup, LookupFailure> {
        Ok(self
            .0
            .desktop_native()?
            .invoke(
                "lexical_sources_lookup",
                &RequestArguments {
                    request: LookupRequest { provider, query },
                },
            )
            .await?)
    }
    pub async fn prepare_kaikki(&self) -> Result<IndexSummary, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("lexical_sources_prepare_kaikki", &())
            .await?)
    }
}

#[cfg(test)]
mod tests {
    use super::{EvidenceLookup, EvidenceOrigin, EvidenceProvider};

    #[test]
    fn decodes_native_local_index_evidence_preview() {
        let response: EvidenceLookup = serde_json::from_str(r#"{
            "provider":"kaikki","query":"学习","origin":"local_index",
            "entries":[{"word":"学习","readings":[{"pinyin":"xuéxí","tags":[]}],"senses":[{"glosses":["to study"]}]}],
            "truncated":false
        }"#).unwrap();
        assert_eq!(response.provider, EvidenceProvider::Kaikki);
        assert_eq!(response.origin, EvidenceOrigin::LocalIndex);
        assert_eq!(response.entries[0].readings[0].pinyin, "xuéxí");
        assert_eq!(response.entries[0].senses[0].glosses[0], "to study");
    }

    #[test]
    fn cached_baidu_evidence_retains_origin_and_definition() {
        let response: EvidenceLookup = serde_json::from_str(r#"{
            "provider":"baidu_hanyu","query":"学习","origin":"cache",
            "entries":[{"kind":"basic_sense","word":"学习","pinyin":"xué xí","definition_zh":"获得知识或技能"}],
            "truncated":true
        }"#).unwrap();
        assert_eq!(response.origin, EvidenceOrigin::Cache);
        assert_eq!(
            response.entries[0].definition_zh.as_deref(),
            Some("获得知识或技能")
        );
        assert!(response.truncated);
    }
}
