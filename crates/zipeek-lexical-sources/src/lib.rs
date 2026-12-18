use std::fmt::Write;
use std::fs;
mod config;
mod error;
mod evidence;
mod kaikki;
mod provider;
mod remote;
mod tools;

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use tokio::sync::{Mutex, Semaphore};

pub use config::{SourceConfig, SourceStatus};
pub use error::SourceError;
pub use evidence::{
    CurriculumEvidence, CurriculumLevel, DefinitionOrigin, Evidence, EvidenceEntry, ExampleEvidence,
    KaikkiEvidence, KaikkiSenseEvidence, LanguageScope, LookupOrigin, MatchKind, ReadingEvidence,
    RelationEvidence, RemoteEvidence,
};
pub use kaikki::{IndexManifest, IndexStatus};
pub use provider::{LookupRequest, Provider};
pub use remote::RemoteEnabled;
pub use tools::{LookupEvent, register_lookup_tool, register_observed_lookup_tool};

use kaikki::KaikkiIndex;
use remote::RemoteSource;

#[derive(Clone)]
pub struct LexicalSources(Arc<Inner>);

struct Inner {
    config: SourceConfig,
    taiwan_mandarin: RemoteSource,
    shufa: RemoteSource,
    build_gate: Arc<Mutex<()>>,
    lookup_gate: Arc<Semaphore>,
    indexing: AtomicBool,
    bytes_indexed: AtomicU64,
    local_lookup_count: AtomicU64,
}

impl LexicalSources {
    pub fn new(config: SourceConfig) -> Self {
        let taiwan_mandarin = RemoteSource::new(
            Provider::TaiwanMandarin,
            config.taiwan_mandarin_enabled,
        );
        let shufa = RemoteSource::new(Provider::Shufa, config.shufa_enabled);
        Self(Arc::new(Inner {
            config,
            taiwan_mandarin,
            shufa,
            build_gate: Arc::new(Mutex::new(())),
            lookup_gate: Arc::new(Semaphore::new(4)),
            indexing: AtomicBool::new(false),
            bytes_indexed: AtomicU64::new(0),
            local_lookup_count: AtomicU64::new(0),
        }))
    }

    pub async fn status(&self) -> Result<SourceStatus, SourceError> {
        let this = self.clone();
        tokio::task::spawn_blocking(move || {
            let kaikki = if this.0.indexing.load(Ordering::Relaxed) {
                IndexStatus::Indexing {
                    bytes_indexed: this.0.bytes_indexed.load(Ordering::Relaxed),
                    source_bytes: this
                        .0
                        .config
                        .kaikki_path
                        .as_ref()
                        .and_then(|path| fs::metadata(path).ok())
                        .map(|metadata| metadata.len()),
                }
            } else if let Some(path) = &this.0.config.kaikki_path {
                KaikkiIndex::status(path, &this.0.config.cache_dir.join("kaikki")).unwrap_or_else(
                    |error| IndexStatus::Failed {
                        error: error.to_string(),
                    },
                )
            } else {
                IndexStatus::Unavailable
            };
            Ok(SourceStatus {
                kaikki,
                taiwan_mandarin_enabled: this.0.taiwan_mandarin.enabled(),
                shufa_enabled: this.0.shufa.enabled(),
                local_lookup_count: this.0.local_lookup_count.load(Ordering::Relaxed),
                taiwan_request_count: this.0.taiwan_mandarin.request_count(),
                shufa_request_count: this.0.shufa.request_count(),
            })
        })
        .await
        .map_err(|error| SourceError::Worker(error.to_string()))?
    }

    pub async fn set_remote_enabled(
        &self,
        provider: Provider,
        enabled: bool,
        settings_path: PathBuf,
    ) -> Result<(), SourceError> {
        let this = self.clone();
        tokio::spawn(async move {
            match provider {
                Provider::TaiwanMandarin => {
                    this.0.taiwan_mandarin.set_enabled(enabled, settings_path).await
                }
                Provider::Shufa => this.0.shufa.set_enabled(enabled, settings_path).await,
                Provider::Kaikki => Err(SourceError::InvalidQuery),
            }
        })
        .await
        .map_err(|error| SourceError::Worker(error.to_string()))?
    }

    pub async fn prepare_kaikki(&self) -> Result<IndexManifest, SourceError> {
        let guard = self.0.build_gate.clone().lock_owned().await;
        let this = self.clone();
        tokio::task::spawn_blocking(move || {
            let _guard = guard;
            let path = this
                .0
                .config
                .kaikki_path
                .as_ref()
                .ok_or(SourceError::MissingSource)?;
            this.0.bytes_indexed.store(0, Ordering::Relaxed);
            this.0.indexing.store(true, Ordering::Relaxed);
            let _active = IndexingGuard(&this.0.indexing);
            let index = KaikkiIndex::open_or_build(
                path,
                &this.0.config.cache_dir.join("kaikki"),
                &this.0.bytes_indexed,
            )?;
            Ok(index.manifest().clone())
        })
        .await
        .map_err(|error| SourceError::Worker(error.to_string()))?
    }

    pub async fn lookup(&self, request: LookupRequest) -> Result<Evidence, SourceError> {
        let query = validated_query(&request.query)?.to_owned();
        match request.provider {
            Provider::TaiwanMandarin => self.0.taiwan_mandarin.lookup(&query).await,
            Provider::Shufa => self.0.shufa.lookup(&query).await,
            Provider::Kaikki => {
                let permit = self
                    .0
                    .lookup_gate
                    .clone()
                    .acquire_owned()
                    .await
                    .map_err(|error| SourceError::Worker(error.to_string()))?;
                let this = self.clone();
                tokio::task::spawn_blocking(move || {
                    let _permit = permit;
                    let path = this
                        .0
                        .config
                        .kaikki_path
                        .as_ref()
                        .ok_or(SourceError::MissingSource)?;
                    let index = KaikkiIndex::open(path, &this.0.config.cache_dir.join("kaikki"))?;
                    this.0.local_lookup_count.fetch_add(1, Ordering::Relaxed);
                    index.lookup(&query)
                })
                .await
                .map_err(|error| SourceError::Worker(error.to_string()))?
            }
        }
    }
}

struct IndexingGuard<'a>(&'a AtomicBool);

impl Drop for IndexingGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

fn validated_query(query: &str) -> Result<&str, SourceError> {
    let trimmed = query.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 128 || query.chars().any(char::is_control) {
        return Err(SourceError::InvalidQuery);
    }
    Ok(trimmed)
}

fn hex(bytes: &[u8]) -> String {
    let mut result = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(result, "{byte:02x}");
    }
    result
}

#[cfg(test)]
mod tests;
