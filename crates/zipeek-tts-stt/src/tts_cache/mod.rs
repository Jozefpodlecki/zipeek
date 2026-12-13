mod config;
mod disk;
mod identity;
mod memory;

pub use identity::{Backend, CacheKey};

use std::{
    fmt::Display,
    collections::HashMap,
    io,
    path::Path,
    sync::{Arc, Mutex, MutexGuard, Weak},
    time::Duration,
};

use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard, OwnedSemaphorePermit, Semaphore};

use crate::{speech::{SpeechError, excessive_neural_duration, synthesis_duration_ms}, speech_workers::ComputeDevice};
use config::DiskConfig;
use disk::DiskCache;
use identity::BackendIdentities;
use memory::TtsAudioCache;
use zipeek_tts_stt_client::cache_protocol::{CacheAction, CacheStatus, PersistenceState};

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
    disk_issue: Option<String>,
    requests: Arc<Semaphore>,
    gates: Mutex<HashMap<String, Weak<AsyncMutex<()>>>>,
}

impl TtsCache {
    pub fn memory_only() -> Self {
        Self::new(None, BackendIdentities::default(), Some("Persistent caching disabled".into()))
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
                return Ok(Self::new(None, BackendIdentities::default(), Some(format!("Disk cache initialization failed; restart after correcting the directory: {}", bounded_error(&error)))));
            }
        };
        let identities =
            BackendIdentities::from_assets(qwen_checkpoint, device, espeak, espeak_data);
        Ok(Self::new(Some(disk), identities, None))
    }

    fn new(disk: Option<DiskCache>, identities: BackendIdentities, disk_issue: Option<String>) -> Self {
        Self {
            memory: Mutex::new(TtsAudioCache::new()),
            disk: Mutex::new(disk),
            identities,
            disk_issue,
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
        let cached = lock(&self.memory).get(key.digest());
        if let Some(wav) = cached {
            tracing::debug!(bytes = wav.len(), "TTS memory cache hit");
            let retry = lock(&self.memory).should_retry(key.digest());
            if retry { self.persist(request, key, &wav).await; }
            return Some(wav);
        }
        if !key.persistent() {
            return None;
        }
        let cache = Arc::clone(self);
        let stem = key.filename_stem().to_owned();
        let key = key.clone();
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
                lock(&cache.memory).insert_tracked(key, wav.clone(), PersistenceState::Persisted);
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
        let permit = if action == CacheAction::Status {
            None
        } else {
            Some(self.requests.clone().try_acquire_many_owned(MAX_REQUESTS as u32).map_err(|_| SpeechError::Busy)?)
        };
        let cache = Arc::clone(self);
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            if matches!(action, CacheAction::ClearMemory | CacheAction::ClearAll) {
                *lock(&cache.memory) = TtsAudioCache::new();
            }
            if action == CacheAction::ClearAll {
                if let Some(disk) = lock(&cache.disk).as_ref() { disk.clear()?; }
            }
            cache.reconcile();
            if action == CacheAction::RetryPersistence {
                let candidates = lock(&cache.memory).retry_candidates();
                for (key, wav) in candidates { cache.write(&key, &wav); }
                cache.reconcile();
            }
            let (disk, disk_issue) = match lock(&cache.disk).as_ref().map(DiskCache::status).transpose() {
                Ok(disk) => (disk, cache.disk_issue.clone()),
                Err(error) => (None, Some(bounded_error(&error))),
            };
            let memory = lock(&cache.memory);
            let (memory_entries, memory_bytes) = memory.usage();
            Ok::<_, SpeechError>(CacheStatus { memory_entries, memory_bytes, disk, disk_issue, recent: memory.recent() })
        }).await.map_err(|_| SpeechError::Inference("TTS cache maintenance task failed".into()))?
    }

    pub fn cached_audio(&self, digest: &str) -> Option<Vec<u8>> {
        lock(&self.memory).get(digest)
    }

    fn reconcile(&self) {
        let disk = lock(&self.disk);
        let mut memory = lock(&self.memory);
        memory.reconcile(|key| match disk.as_ref() {
            Some(disk) => disk.contains(key.filename_stem()).map_err(|error| bounded_error(&error)),
            None => Ok(false),
        });
    }

    fn write(&self, key: &CacheKey, wav: &[u8]) {
        if key.backend_label() == "qwen" && synthesis_duration_ms(wav).is_some_and(|duration| excessive_neural_duration(key.text(), duration)) {
            lock(&self.memory).update(key.digest(), PersistenceState::Disabled("Abnormal short-phrase duration; retained for inspection only".into()));
            return;
        }
        let result = {
            let disk = lock(&self.disk);
            match disk.as_ref() {
                Some(disk) => disk.insert(key.filename_stem(), wav, &key.metadata()),
                None => Err(io::Error::other("Persistent cache unavailable")),
            }
        };
        let state = match result {
            Ok(()) => {
                tracing::info!(cache_key = key.digest(), backend = key.backend_label(), duration_ms = ?synthesis_duration_ms(wav), "TTS cache persistence completed");
                PersistenceState::Persisted
            },
            Err(error) => {
                tracing::warn!(%error, cache_key = key.digest(), backend = key.backend_label(), "TTS disk cache write failed");
                PersistenceState::Failed(bounded_error(&error))
            }
        };
        lock(&self.memory).update(key.digest(), state);
        self.reconcile();
    }

    async fn persist(self: &Arc<Self>, request: &RequestGuard, key: &CacheKey, wav: &[u8]) {
        lock(&self.memory).update(key.digest(), PersistenceState::Pending);
        let cache = Arc::clone(self);
        let owned_key = key.clone();
        let wav = wav.to_vec();
        let lease = request.clone();
        if let Err(error) = tokio::task::spawn_blocking(move || {
            let _lease = lease;
            cache.write(&owned_key, &wav);
        }).await {
            tracing::warn!(%error, "TTS disk cache write task failed");
            lock(&self.memory).update(key.digest(), PersistenceState::Failed(bounded_error(&error)));
        }
    }

    pub async fn insert(self: &Arc<Self>, request: &RequestGuard, key: &CacheKey, wav: &[u8]) {
        let state = if let Some(issue) = &self.disk_issue {
            PersistenceState::Disabled(issue.clone())
        } else if !key.persistent() {
            PersistenceState::Disabled(format!("Backend fingerprint unavailable: {}. Restart after checking model files.", key.identity_issue().unwrap_or("model identity not configured")))
        } else {
            PersistenceState::Pending
        };
        let persist = state == PersistenceState::Pending;
        lock(&self.memory).insert_tracked(key.clone(), wav.to_vec(), state);
        if persist { self.persist(request, key, wav).await; }
    }

}

fn bounded_error(error: &impl Display) -> String {
    error.to_string().chars().take(240).collect()
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|error| error.into_inner())
}

#[cfg(test)]
mod tests {
    use super::{Arc, Backend, CacheAction, PersistenceState, SpeechError, TtsCache};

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
        let snapshot = cache.maintain(CacheAction::Status).await.unwrap();
        assert_eq!(snapshot.recent[0].text, "隆重");
        assert!(matches!(&snapshot.recent[0].persistence, PersistenceState::Disabled(_)));
        assert_eq!(cache.cached_audio(key.digest()), Some(vec![1, 2, 3]));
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
