use std::{collections::VecDeque, time::{Duration, Instant}};
use super::identity::CacheKey;
use crate::speech::*;
use zipeek_tts_stt_client::cache_protocol::*;

pub const TTS_CACHE_ENTRIES: usize = 20;
pub const TTS_CACHE_MAX_BYTES: usize = 32 * 1024 * 1024;

struct CachedAudio {
    key: String,
    wav: Vec<u8>,
    tracking: Option<Tracking>,
}

struct Tracking {
    key: CacheKey,
    state: PersistenceState,
    updated: Instant,
}

pub struct TtsAudioCache {
    entries: VecDeque<CachedAudio>,
    bytes: usize,
}

impl TtsAudioCache {
    pub fn new() -> Self {
        Self {
            entries: VecDeque::new(),
            bytes: 0,
        }
    }

    pub fn usage(&self) -> (u32, u64) {
        (self.entries.len() as u32, self.bytes as u64)
    }

    pub fn get(&mut self, key: &str) -> Option<Vec<u8>> {
        let position = self.entries.iter().position(|entry| entry.key == key)?;
        let entry = self.entries.remove(position)?;
        let wav = entry.wav.clone();
        self.entries.push_back(entry);
        Some(wav)
    }

    pub fn insert_tracked(&mut self, key: CacheKey, wav: Vec<u8>, state: PersistenceState) {
        let digest = key.digest().to_owned();
        self.insert(digest.clone(), wav);
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.key == digest) {
            entry.tracking = Some(Tracking { key, state, updated: Instant::now() });
        }
    }

    pub fn update(&mut self, digest: &str, state: PersistenceState) {
        if let Some(tracking) = self.entries.iter_mut().find(|entry| entry.key == digest).and_then(|entry| entry.tracking.as_mut()) {
            tracking.state = state;
            tracking.updated = Instant::now();
        }
    }

    pub fn should_retry(&self, digest: &str) -> bool {
        self.entries.iter().find(|entry| entry.key == digest).and_then(|entry| entry.tracking.as_ref()).is_some_and(|tracking| {
            matches!(&tracking.state, PersistenceState::Missing) ||
                (matches!(&tracking.state, PersistenceState::Failed(_) | PersistenceState::Pending) && tracking.updated.elapsed() >= Duration::from_secs(30))
        })
    }

    pub fn retry_candidates(&self) -> Vec<(CacheKey, Vec<u8>)> {
        self.entries.iter().filter_map(|entry| {
            let tracking = entry.tracking.as_ref()?;
            (tracking.key.persistent() && !matches!(&tracking.state, PersistenceState::Persisted | PersistenceState::Disabled(_)))
                .then(|| (tracking.key.clone(), entry.wav.clone()))
        }).collect()
    }

    pub fn reconcile(&mut self, mut exists: impl FnMut(&CacheKey) -> Result<Option<PersistenceState>, String>) {
        for entry in &mut self.entries {
            if let Some(tracking) = entry.tracking.as_mut() {
                if matches!(&tracking.state, PersistenceState::Persisted | PersistenceState::Recovery(_)) {
                    match exists(&tracking.key) {
                        Ok(Some(PersistenceState::Recovery(_))) if matches!(&tracking.state, PersistenceState::Recovery(_)) => {},
                        Ok(Some(state)) => tracking.state = state,
                        Ok(None) => tracking.state = PersistenceState::Missing,
                        Err(error) => tracking.state = PersistenceState::Failed(error),
                    }
                }
            }
        }
    }

    pub fn recent(&self) -> Vec<CacheEntry> {
        self.entries.iter().rev().filter_map(|entry| {
            let tracking = entry.tracking.as_ref()?;
            Some(CacheEntry {
                key: entry.key.clone(),
                text: tracking.key.text().chars().take(160).collect(),
                backend: tracking.key.backend_label().into(),
                duration_ms: synthesis_duration_ms(&entry.wav),
                duration_outlier: tracking.key.backend_label() == "qwen" && synthesis_duration_ms(&entry.wav).is_some_and(|duration| excessive_neural_duration(tracking.key.text(), duration)),
                bytes: entry.wav.len() as u64,
                persistence: tracking.state.clone(),
                filename: if matches!(&tracking.state, PersistenceState::Recovery(_)) {
                    format!("recovery/{}.wav", tracking.key.filename_stem())
                } else {
                    format!("{}.flac", tracking.key.filename_stem())
                },
            })
        }).collect()
    }

    fn insert(&mut self, key: String, wav: Vec<u8>) {
        if wav.len() > TTS_CACHE_MAX_BYTES {
            return;
        }
        if let Some(position) = self.entries.iter().position(|entry| entry.key == key) {
            if let Some(previous) = self.entries.remove(position) {
                self.bytes -= previous.wav.len();
            }
        }
        self.bytes += wav.len();
        self.entries.push_back(CachedAudio { key, wav, tracking: None });
        while self.entries.len() > TTS_CACHE_ENTRIES || self.bytes > TTS_CACHE_MAX_BYTES {
            if let Some(evicted) = self.entries.pop_front() {
                self.bytes -= evicted.wav.len();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tts_cache::identity::*;
    use zipeek_tts_stt_client::cache_protocol::PersistenceState;

    #[test]
    fn tracked_entries_expose_identity_and_failure_without_losing_audio() {
        let mut cache = TtsAudioCache::new();
        let key = BackendIdentities::default().key(Backend::Qwen, "一眼");
        cache.insert_tracked(key.clone(), vec![1, 2, 3], PersistenceState::Pending);
        cache.update(key.digest(), PersistenceState::Failed("disk write failed".into()));
        assert_eq!(cache.recent()[0].text, "一眼");
        assert_eq!(cache.recent()[0].persistence, PersistenceState::Failed("disk write failed".into()));
        assert_eq!(cache.get(key.digest()), Some(vec![1, 2, 3]));
        assert!(!cache.should_retry(key.digest()));
        assert_eq!(synthesis_duration_ms(&[1, 2, 3]), None);
        cache.update(key.digest(), PersistenceState::Persisted);
        cache.reconcile(|_| Ok(None));
        assert_eq!(cache.recent()[0].persistence, PersistenceState::Missing);
        assert!(cache.should_retry(key.digest()));
    }

    #[test]
    fn retains_only_twenty_most_recent_entries() {
        let mut cache = TtsAudioCache::new();
        for index in 0..21 {
            cache.insert(index.to_string(), vec![index as u8]);
        }
        assert!(cache.get("0").is_none());
        assert_eq!(cache.get("1"), Some(vec![1]));
        assert_eq!(cache.get("20"), Some(vec![20]));
    }

    #[test]
    fn reads_make_entries_recent_and_updates_replace_audio() {
        let mut cache = TtsAudioCache::new();
        for index in 0..20 {
            cache.insert(index.to_string(), vec![index as u8]);
        }
        assert_eq!(cache.get("0"), Some(vec![0]));
        cache.insert("20".into(), vec![20]);
        assert_eq!(cache.get("0"), Some(vec![0]));
        assert!(cache.get("1").is_none());
        cache.insert("0".into(), vec![99]);
        assert_eq!(cache.get("0"), Some(vec![99]));
    }

    #[test]
    fn cache_instances_do_not_share_speech_results() {
        let mut first = TtsAudioCache::new();
        let mut second = TtsAudioCache::new();
        first.insert("qwen:你好".into(), vec![1, 2, 3]);
        assert_eq!(second.get("qwen:你好"), None);
        second.insert("qwen:你好".into(), vec![4, 5, 6]);
        assert_eq!(first.get("qwen:你好"), Some(vec![1, 2, 3]));
        assert_eq!(second.get("qwen:你好"), Some(vec![4, 5, 6]));
    }

    #[test]
    fn synthesis_backends_have_separate_cache_keys() {
        let mut cache = TtsAudioCache::new();
        cache.insert("qwen:你好".into(), vec![1]);
        cache.insert("espeak:你好".into(), vec![2]);
        assert_eq!(cache.get("qwen:你好"), Some(vec![1]));
        assert_eq!(cache.get("espeak:你好"), Some(vec![2]));
    }

    #[test]
    fn enforces_memory_budget_and_does_not_cache_oversized_audio() {
        let mut cache = TtsAudioCache::new();
        cache.insert("first".into(), vec![1; 20 * 1024 * 1024]);
        cache.insert("second".into(), vec![2; 20 * 1024 * 1024]);
        assert!(cache.get("first").is_none());
        assert_eq!(
            cache.get("second").map(|wav| wav.len()),
            Some(20 * 1024 * 1024)
        );
        cache.insert("huge".into(), vec![3; TTS_CACHE_MAX_BYTES + 1]);
        assert!(cache.get("huge").is_none());
    }
}
