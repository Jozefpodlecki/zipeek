mod config;
mod disk;
mod identity;
mod memory;

pub use identity::{Backend, CacheKey};

use std::{
    collections::HashMap,
    io,
    path::Path,
    sync::{Arc, Mutex, MutexGuard, Weak},
    time::Duration,
};

use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, OwnedSemaphorePermit, Semaphore};

use crate::{speech::SpeechError, speech_workers::ComputeDevice};
use config::DiskConfig;
use disk::DiskCache;
use identity::BackendIdentities;
use memory::TtsAudioCache;
use zipeek_tts_stt_client::cache_protocol::{CacheAction, CacheStatus};

const MAX_REQUESTS: usize = 32;
const DUPLICATE_WAIT: Duration = Duration::from_secs(190);

#[derive(Clone)]
pub struct RequestGuard {
    _lease: Arc<RequestLease>,
}

struct RequestLease {
    _slot: OwnedSemaphorePermit,
    _key: OwnedMutexGuard<()>,
}

pub struct TtsCache {
    memory: Mutex<TtsAudioCache>,
    disk: Mutex<Option<DiskCache>>,
    identities: BackendIdentities,
    requests: Arc<Semaphore>,
    gates: Mutex<HashMap<String, Weak<AsyncMutex<()>>>>,
}

impl TtsCache {
    pub fn memory_only() -> Self {
        Self::new(None, BackendIdentities::default())
    }

    pub fn from_env(
        qwen_checkpoint: &Path,
        device: ComputeDevice,
        espeak: &Path,
        espeak_data: &Path,
    ) -> io::Result<Self> {
        let Some(config) = DiskConfig::from_env()? else {
            tracing::info!("persistent TTS cache disabled");
            return Ok(Self::memory_only());
        };
        let disk = match DiskCache::open(config) {
            Ok(cache) => cache,
            Err(error) => {
                tracing::warn!(%error, "TTS disk cache unavailable; using memory only");
                return Ok(Self::memory_only());
            }
        };
        let identities =
            BackendIdentities::from_assets(qwen_checkpoint, device, espeak, espeak_data);
        Ok(Self::new(Some(disk), identities))
    }

    fn new(disk: Option<DiskCache>, identities: BackendIdentities) -> Self {
        Self {
            memory: Mutex::new(TtsAudioCache::new()),
            disk: Mutex::new(disk),
            identities,
            requests: Arc::new(Semaphore::new(MAX_REQUESTS)),
            gates: Mutex::new(HashMap::new()),
        }
    }

    pub fn key(&self, backend: Backend, text: &str) -> CacheKey {
        self.identities.key(backend, text)
    }

    pub async fn guard(&self, key: &CacheKey) -> Result<RequestGuard, SpeechError> {
        let slot = self
            .requests
            .clone()
            .try_acquire_owned()
            .map_err(|_| SpeechError::Busy)?;
        let gate = {
            let mut gates = lock(&self.gates);
            gates.retain(|_, gate| gate.strong_count() > 0);
            if let Some(gate) = gates.get(key.digest()).and_then(Weak::upgrade) {
                gate
            } else {
                let gate = Arc::new(AsyncMutex::new(()));
                gates.insert(key.digest().to_owned(), Arc::downgrade(&gate));
                gate
            }
        };
        let key = tokio::time::timeout(DUPLICATE_WAIT, gate.lock_owned())
            .await
            .map_err(|_| SpeechError::Timeout("waiting for duplicate TTS request timed out"))?;
        Ok(RequestGuard {
            _lease: Arc::new(RequestLease {
                _slot: slot,
                _key: key,
            }),
        })
    }

    pub async fn get(self: &Arc<Self>, request: &RequestGuard, key: &CacheKey) -> Option<Vec<u8>> {
        if let Some(wav) = lock(&self.memory).get(key.digest()) {
            tracing::debug!(bytes = wav.len(), "TTS memory cache hit");
            return Some(wav);
        }
        if !key.persistent() {
            return None;
        }
        let cache = Arc::clone(self);
        let stem = key.filename_stem().to_owned();
        let key = key.digest().to_owned();
        let lease = request.clone();
        match tokio::task::spawn_blocking(move || {
            let _lease = lease;
            let wav = {
                let disk = lock(&cache.disk);
                disk.as_ref()
                    .map(|disk| disk.get(&stem))
                    .transpose()?
                    .flatten()
            };
            if let Some(ref wav) = wav {
                lock(&cache.memory).insert(key, wav.clone());
            }
            Ok::<_, io::Error>(wav)
        })
        .await
        {
            Ok(Ok(Some(wav))) => {
                tracing::info!(bytes = wav.len(), "TTS disk cache hit");
                Some(wav)
            }
            Ok(Ok(None)) => {
                tracing::debug!("TTS disk cache miss");
                None
            }
            Ok(Err(error)) => {
                tracing::warn!(%error, "TTS disk cache read failed");
                None
            }
            Err(error) => {
                tracing::warn!(%error, "TTS disk cache read task failed");
                None
            }
        }
    }

    pub async fn maintain(
        self: &Arc<Self>,
        action: CacheAction,
    ) -> Result<CacheStatus, SpeechError> {
        let permit = self
            .requests
            .clone()
            .try_acquire_many_owned(MAX_REQUESTS as u32)
            .map_err(|_| SpeechError::Busy)?;
        let cache = Arc::clone(self);
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            let mut memory = lock(&cache.memory);
            if action != CacheAction::Status {
                *memory = TtsAudioCache::new();
            }
            let (memory_entries, memory_bytes) = memory.usage();
            let disk = lock(&cache.disk);
            if action == CacheAction::ClearAll {
                if let Some(disk) = disk.as_ref() {
                    disk.clear()?;
                }
            }
            let disk = disk.as_ref().map(DiskCache::status).transpose()?;
            Ok::<_, SpeechError>(CacheStatus {
                memory_entries,
                memory_bytes,
                disk,
            })
        })
        .await
        .map_err(|_| SpeechError::Inference("TTS cache maintenance task failed".into()))?
    }

    pub async fn insert(self: &Arc<Self>, request: &RequestGuard, key: &CacheKey, wav: &[u8]) {
        lock(&self.memory).insert(key.digest().to_owned(), wav.to_vec());
        if !key.persistent() {
            return;
        }
        let cache = Arc::clone(self);
        let key = key.clone();
        let wav = wav.to_vec();
        let lease = request.clone();
        match tokio::task::spawn_blocking(move || {
            let _lease = lease;
            let disk = lock(&cache.disk);
            if let Some(disk) = disk.as_ref() {
                disk.insert(key.filename_stem(), &wav, &key.metadata())?;
            }
            Ok::<(), io::Error>(())
        })
        .await
        {
            Ok(Ok(())) => {}
            Ok(Err(error)) => tracing::warn!(%error, "TTS disk cache write failed"),
            Err(error) => tracing::warn!(%error, "TTS disk cache write task failed"),
        }
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn maintenance_requires_exclusive_admission_and_clears_memory() {
        let cache = Arc::new(TtsCache::memory_only());
        let key = cache.key(Backend::Qwen, "隆重");
        let guard = cache.guard(&key).await.unwrap();
        cache.insert(&guard, &key, &[1, 2, 3]).await;
        assert!(matches!(
            cache.maintain(CacheAction::ClearAll).await,
            Err(SpeechError::Busy)
        ));
        drop(guard);
        assert_eq!(
            cache
                .maintain(CacheAction::Status)
                .await
                .unwrap()
                .memory_entries,
            1
        );
        assert_eq!(
            cache
                .maintain(CacheAction::ClearMemory)
                .await
                .unwrap()
                .memory_entries,
            0
        );
        let guard = cache.guard(&key).await.unwrap();
        assert!(cache.get(&guard, &key).await.is_none());
    }

    #[tokio::test]
    async fn duplicate_requests_recheck_memory_after_first_request() {
        let cache = Arc::new(TtsCache::memory_only());
        let key = cache.key(Backend::Qwen, "你好");
        let guard = cache.guard(&key).await.unwrap();
        let second = cache.clone();
        let task = tokio::spawn(async move {
            let key = second.key(Backend::Qwen, "你好");
            let _guard = second.guard(&key).await.unwrap();
            second.get(&_guard, &key).await
        });
        cache.insert(&guard, &key, &[1, 2, 3]).await;
        drop(guard);
        assert_eq!(task.await.unwrap(), Some(vec![1, 2, 3]));
    }
}
