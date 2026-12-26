mod lookup_failure;

pub use lookup_failure::{LookupFailure, LookupFailureKind};

use crate::*;
use serde::{Deserialize, Serialize};
use zipeek_db::refinement::*;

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
    pub taiwan_mandarin_enabled: bool,
    pub shufa_enabled: bool,
    pub local_lookup_count: u64,
    pub taiwan_request_count: u64,
    pub shufa_request_count: u64,
}

#[derive(Serialize)]
struct RemoteEnabledArguments {
    provider: EvidenceProvider,
    enabled: bool,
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
    TaiwanMandarin,
    Shufa,
}

impl EvidenceProvider {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kaikki => "kaikki",
            Self::TaiwanMandarin => "taiwan_mandarin",
            Self::Shufa => "shufa",
        }
    }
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
    pub traditional: Option<String>,
    pub pinyin: Option<String>,
    pub zhuyin: Option<String>,
    pub definition: Option<String>,
    pub definition_origin: Option<DefinitionOrigin>,
    #[serde(default)]
    pub parts_of_speech: Vec<String>,
    pub pos_label: Option<String>,
    pub stable_key: Option<String>,
    pub taiwan_rank: Option<u64>,
    pub tocfl_level_name: Option<String>,
    #[serde(default)]
    pub curricula: Vec<CurriculumPreview>,
    #[serde(default)]
    pub readings: Vec<EvidenceReadingPreview>,
    #[serde(default)]
    pub senses: Vec<EvidenceSensePreview>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefinitionOrigin {
    AiGenerated,
    CcCedictDerived,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CurriculumPreview {
    pub code: String,
    pub name: String,
    pub levels: Vec<CurriculumLevelPreview>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CurriculumLevelPreview {
    pub start: u32,
    pub end: u32,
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
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_stop", &())
            .await?)
    }
    pub async fn worker_status(&self) -> Result<WorkerStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_worker_status", &())
            .await?)
    }
    pub async fn status(&self) -> Result<RefinementStatus, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke("refinement_status", &())
            .await?)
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
    pub async fn set_remote_enabled(
        &self,
        provider: EvidenceProvider,
        enabled: bool,
    ) -> Result<bool, ServiceError> {
        Ok(self
            .0
            .desktop_native()?
            .invoke(
                "lexical_sources_set_remote_enabled",
                &RemoteEnabledArguments { provider, enabled },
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
    use super::*;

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
    fn remote_evidence_retains_origin_and_definition() {
        let response: EvidenceLookup = serde_json::from_str(r#"{
            "provider":"shufa","query":"学习","origin":"remote",
            "entries":[{"word":"学习","traditional":"學習","pinyin":"xué xí","definition":"to study","definition_origin":"cc_cedict_derived","stable_key":"lex:v1:fixture","curricula":[{"code":"HSK3","name":"HSK 3.0","levels":[{"start":1,"end":1}]}]}],
            "truncated":true
        }"#).unwrap();
        assert_eq!(response.origin, EvidenceOrigin::Remote);
        assert_eq!(response.entries[0].definition.as_deref(), Some("to study"));
        assert_eq!(
            response.entries[0].definition_origin,
            Some(DefinitionOrigin::CcCedictDerived)
        );
        assert_eq!(response.entries[0].traditional.as_deref(), Some("學習"));
        assert_eq!(
            response.entries[0].stable_key.as_deref(),
            Some("lex:v1:fixture")
        );
        assert_eq!(response.entries[0].curricula[0].levels[0].start, 1);
        assert!(response.truncated);
    }
}
