use std::fmt::Write;
use std::fs;
mod baidu;
mod config;
mod error;
mod evidence;
mod kaikki;
mod provider;
mod tools;

use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
};

use tokio::sync::{Mutex, Semaphore};

pub use baidu::BaiduMode;
pub use config::{SourceConfig, SourceStatus};
pub use error::SourceError;
pub use evidence::{
    BaiduEvidence, Evidence, EvidenceEntry, ExampleEvidence, KaikkiEvidence, KaikkiSenseEvidence,
    LanguageScope, LookupOrigin, MatchKind, ReadingEvidence, RelationEvidence,
};
pub use kaikki::{IndexManifest, IndexStatus};
pub use provider::{LookupRequest, Provider};
pub use tools::{register_lookup_tool, register_observed_lookup_tool};

use baidu::BaiduSource;
use kaikki::KaikkiIndex;

#[derive(Clone)]
pub struct LexicalSources(Arc<Inner>);

struct Inner {
    config: SourceConfig,
    baidu: BaiduSource,
    build_gate: Arc<Mutex<()>>,
    lookup_gate: Arc<Semaphore>,
    indexing: AtomicBool,
    bytes_indexed: AtomicU64,
}

impl LexicalSources {
    pub fn new(config: SourceConfig) -> Result<Self, SourceError> {
        let baidu = BaiduSource::new(config.cache_dir.join("baidu-hanyu"), config.baidu_mode)?;
        Ok(Self(Arc::new(Inner {
            config,
            baidu,
            build_gate: Arc::new(Mutex::new(())),
            lookup_gate: Arc::new(Semaphore::new(4)),
            indexing: AtomicBool::new(false),
            bytes_indexed: AtomicU64::new(0),
        })))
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
                baidu_mode: this.0.baidu.mode(),
            })
        })
        .await
        .map_err(|error| SourceError::Worker(error.to_string()))?
    }

    pub async fn set_baidu_mode(
        &self,
        mode: BaiduMode,
        settings_path: PathBuf,
    ) -> Result<(), SourceError> {
        let this = self.clone();
        tokio::spawn(async move { this.0.baidu.set_mode(mode, settings_path).await })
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
            Provider::BaiduHanyu => self.0.baidu.lookup(&query).await,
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
