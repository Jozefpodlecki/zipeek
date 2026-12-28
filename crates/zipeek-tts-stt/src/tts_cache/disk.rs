#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    collections::BTreeMap,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime},
};

use super::config::DiskConfig;
use crate::{audio_codec::*, speech::finalize_synthesis_wav};
use zipeek_tts_stt_client::cache_protocol::*;

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct DiskCache {
    directory: PathBuf,
    recovery: PathBuf,
    max_bytes: u64,
}

pub(super) struct DiskHit {
    pub wav: Vec<u8>,
    pub state: PersistenceState,
}

struct CacheFile {
    path: PathBuf,
    bytes: u64,
    last_used: SystemTime,
}

#[derive(Default)]
struct Entry {
    flac: Option<CacheFile>,
    recovery: Option<CacheFile>,
}

impl Entry {
    fn files(&self) -> impl Iterator<Item = &CacheFile> {
        self.flac.iter().chain(self.recovery.iter())
    }

    fn bytes(&self) -> u64 {
        self.files().map(|file| file.bytes).sum()
    }

    fn last_used(&self) -> SystemTime {
        self.files()
            .map(|file| file.last_used)
            .max()
            .unwrap_or(SystemTime::UNIX_EPOCH)
    }

    fn state(&self) -> PersistenceState {
        if self.flac.is_some() {
            PersistenceState::Persisted
        } else {
            PersistenceState::Recovery("Original WAV saved; FLAC unavailable".into())
        }
    }
}

fn stage_error(stage: &str, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{stage}: {error}"))
}

fn private_directory(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    builder.mode(0o700);
    builder.create(path)?;
    Ok(())
}

impl DiskCache {
    pub fn open(config: DiskConfig) -> io::Result<Self> {
        private_directory(&config.directory)?;
        let directory = config.directory.canonicalize()?;
        let recovery = directory.join("recovery");
        private_directory(&recovery)?;
        if !fs::symlink_metadata(&recovery)?.is_dir() {
            return Err(io::Error::other(
                "TTS recovery location is not a regular directory",
            ));
        }
        let cache = Self {
            directory,
            recovery,
            max_bytes: config.max_bytes,
        };
        cache.adopt_filenames()?;
        cache.prune(None)?;
        tracing::info!(
            directory = %cache.directory.display(), max_bytes = cache.max_bytes,
            max_entries = MAX_ENTRIES, "persistent TTS cache ready"
        );
        Ok(cache)
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    // Rename only the previous, strictly recognized, generated FLAC filenames.
    // The digest and contents remain unchanged; no encoding or verification is performed.
    fn adopt_filenames(&self) -> io::Result<()> {
        for item in fs::read_dir(&self.directory)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let name = item.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            let Some(stem) = name
                .strip_prefix("tts-")
                .and_then(|name| name.strip_suffix(".flac"))
            else {
                continue;
            };
            if parse_stem(stem).is_none() {
                continue;
            }
            let destination = self.flac_path(stem);
            match fs::symlink_metadata(&destination) {
                Err(error) if error.kind() == io::ErrorKind::NotFound => {
                    fs::rename(item.path(), destination)?;
                }
                Ok(_) => {
                    tracing::warn!("Existing cache filename collision; original file left intact")
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn entries(&self) -> io::Result<BTreeMap<String, Entry>> {
        let mut entries: BTreeMap<String, Entry> = BTreeMap::new();
        for (directory, extension, recovery) in [
            (&self.directory, ".flac", false),
            (&self.recovery, ".wav", true),
        ] {
            for item in fs::read_dir(directory)? {
                let item = item?;
                if !item.file_type()?.is_file() {
                    continue;
                }
                let name = item.file_name();
                let Some(stem) = name.to_str().and_then(|name| name.strip_suffix(extension)) else {
                    continue;
                };
                if parse_stem(stem).is_none() {
                    continue;
                }
                let metadata = item.metadata()?;
                let file = CacheFile {
                    path: item.path(),
                    bytes: metadata.len(),
                    last_used: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                };
                let entry = entries.entry(stem.to_owned()).or_default();
                if recovery {
                    entry.recovery = Some(file);
                } else {
                    entry.flac = Some(file);
                }
            }
        }
        Ok(entries)
    }

    pub fn status(&self) -> io::Result<DiskCacheStatus> {
        let entries = self.entries()?;
        Ok(DiskCacheStatus {
            directory: self.directory.to_string_lossy().into_owned(),
            entries: entries.len() as u32,
            recovery_entries: entries
                .values()
                .filter(|entry| entry.flac.is_none())
                .count() as u32,
            bytes: entries.values().map(Entry::bytes).sum(),
            max_bytes: self.max_bytes,
        })
    }

    pub fn list(&self) -> io::Result<Vec<CacheEntry>> {
        let mut entries: Vec<_> = self.entries()?.into_iter().collect();
        entries.sort_by(|(left_key, left), (right_key, right)| {
            right
                .last_used()
                .cmp(&left.last_used())
                .then_with(|| left_key.cmp(right_key))
        });
        Ok(entries
            .into_iter()
            .take(MAX_ENTRIES)
            .filter_map(|(stem, entry)| {
                let (text, backend, digest) = parse_stem(&stem)?;
                let filename = if entry.flac.is_some() {
                    format!("{stem}.flac")
                } else {
                    format!("recovery/{stem}.wav")
                };
                Some(CacheEntry {
                    key: digest.to_owned(),
                    text: text.to_owned(),
                    backend: backend.to_owned(),
                    duration_ms: None,
                    duration_outlier: false,
                    bytes: entry.bytes(),
                    persistence: entry.state(),
                    filename,
                })
            })
            .collect())
    }

    pub fn clear(&self) -> io::Result<()> {
        for entry in self.entries()?.values() {
            for file in entry.files() {
                remove_if_present(&file.path)?;
            }
        }
        self.clean_parts(true)
    }

    fn clean_parts(&self, all: bool) -> io::Result<()> {
        for directory in [&self.directory, &self.recovery] {
            for item in fs::read_dir(directory)? {
                let item = item?;
                if !item.file_type()?.is_file()
                    || !item.file_name().to_str().is_some_and(is_temporary_filename)
                {
                    continue;
                }
                if all
                    || item
                        .metadata()?
                        .modified()
                        .ok()
                        .and_then(|time| time.elapsed().ok())
                        .is_some_and(|age| age > Duration::from_secs(86_400))
                {
                    remove_if_present(&item.path())?;
                }
            }
        }
        Ok(())
    }

    pub fn get_by_digest(&self, digest: &str) -> io::Result<Option<DiskHit>> {
        if !valid_cache_digest(digest.as_bytes()) {
            return Ok(None);
        }
        for stem in self.entries()?.keys() {
            if parse_stem(stem).is_some_and(|(_, _, key)| key == digest) {
                return self.get(stem);
            }
        }
        Ok(None)
    }

    pub fn get(&self, stem: &str) -> io::Result<Option<DiskHit>> {
        if parse_stem(stem).is_none() {
            return Ok(None);
        }
        let flac_path = self.flac_path(stem);
        let recovery_path = self.recovery_path(stem);
        let mut decode_issue = None;
        match self.read(&flac_path) {
            Ok(Some(bytes)) => match decode_cache_flac(&bytes) {
                Ok(wav) => {
                    touch(&flac_path);
                    // Successful normal playback makes the original recovery copy redundant.
                    if let Err(error) = remove_if_present(&recovery_path) {
                        tracing::warn!(%error, "could not retire TTS recovery WAV");
                    }
                    return Ok(Some(DiskHit {
                        wav,
                        state: PersistenceState::Persisted,
                    }));
                }
                Err(error) => {
                    tracing::warn!(%error, "TTS FLAC playback decode failed");
                    decode_issue = Some(error.to_string());
                }
            },
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, "TTS FLAC read failed");
            }
        }
        if let Some(wav) = self.read(&recovery_path)? {
            let wav = finalize_synthesis_wav(wav).map_err(io::Error::other)?;
            touch(&recovery_path);
            if decode_issue.is_some() {
                // Remove a decoder-rejected derivative only after the original is available.
                if let Err(error) = remove_if_present(&flac_path) {
                    tracing::warn!(%error, "could not remove unreadable FLAC derivative");
                }
            }
            let reason =
                decode_issue.unwrap_or_else(|| "Original WAV saved; FLAC unavailable".into());
            return Ok(Some(DiskHit {
                wav,
                state: PersistenceState::Recovery(reason.chars().take(200).collect()),
            }));
        }
        // Without a recovery copy, leave an unreadable file available for
        // manual inspection; a subsequent successful synthesis can replace it.
        Ok(None)
    }

    fn read(&self, path: &Path) -> io::Result<Option<Vec<u8>>> {
        let metadata = match fs::symlink_metadata(path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !metadata.is_file()
            || metadata.len() == 0
            || metadata.len() > MAX_FILE_BYTES.min(self.max_bytes)
        {
            return Ok(None);
        }
        let mut bytes = Vec::with_capacity(metadata.len() as usize);
        fs::File::open(path)?
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_FILE_BYTES.min(self.max_bytes) {
            return Ok(None);
        }
        Ok(Some(bytes))
    }

    pub fn insert(
        &self,
        stem: &str,
        wav: &[u8],
        tags: &[(&str, &str)],
    ) -> io::Result<PersistenceState> {
        if parse_stem(stem).is_none() {
            return Err(io::Error::other("invalid cache filename"));
        }
        let recovery_path = self.recovery_path(stem);
        // Save the already generated original before attempting compression.
        // No round-trip check, no synchronous FLAC decoding, no new synthesis.
        let recovery = self.publish(&recovery_path, wav);
        let recoverable = recovery.is_ok();
        let flac_result = (|| {
            let bytes = encode_cache_flac(wav, tags).map_err(io::Error::other)?;
            if recoverable && bytes.len() as u64 + wav.len() as u64 > self.max_bytes {
                return Err(io::Error::other(
                    "FLAC and recovery WAV exceed cache budget",
                ));
            }
            self.publish(&self.flac_path(stem), &bytes)
        })();
        let state = match (flac_result, recovery) {
            (Ok(()), _) => PersistenceState::Persisted,
            (Err(error), Ok(())) => {
                let previous = self.flac_path(stem);
                match fs::symlink_metadata(&previous) {
                    Ok(metadata) if metadata.is_file() => fs::remove_file(previous)
                        .map_err(|error| stage_error("retire superseded FLAC", error))?,
                    Ok(_) => {}
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(stage_error("inspect superseded FLAC", error)),
                }
                tracing::warn!(%error, "FLAC write failed; original WAV persisted");
                PersistenceState::Recovery(error.to_string().chars().take(200).collect())
            }
            (Err(flac), Err(wav)) => {
                return Err(io::Error::other(format!(
                    "FLAC: {flac}; recovery WAV: {wav}"
                )));
            }
        };
        self.prune(Some(stem))?;
        tracing::info!(?state, "TTS audio persisted");
        Ok(state)
    }

    fn publish(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        if bytes.is_empty() || bytes.len() as u64 > MAX_FILE_BYTES.min(self.max_bytes) {
            return Err(io::Error::other("audio exceeds cache file or byte limit"));
        }
        if let Ok(metadata) = fs::symlink_metadata(path) {
            if !metadata.is_file() {
                return Err(io::Error::other("cache destination is not a regular file"));
            }
        }
        let directory = path
            .parent()
            .ok_or_else(|| io::Error::other("missing cache parent"))?;
        let temporary = directory.join(format!(
            ".tts-{}-{}-{}.part",
            std::process::id(),
            SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        options.mode(0o600);
        let mut file = options
            .open(&temporary)
            .map_err(|error| stage_error("create temporary audio", error))?;
        let written = file.write_all(bytes).and_then(|()| file.sync_all());
        drop(file);
        let result = written.and_then(|()| fs::rename(&temporary, path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result.map_err(|error| stage_error("publish cache audio", error))
    }

    pub fn state(&self, stem: &str) -> io::Result<Option<PersistenceState>> {
        if parse_stem(stem).is_none() {
            return Ok(None);
        }
        for (path, state) in [
            (self.flac_path(stem), PersistenceState::Persisted),
            (
                self.recovery_path(stem),
                PersistenceState::Recovery("Original WAV saved; FLAC unavailable".into()),
            ),
        ] {
            match fs::symlink_metadata(path) {
                Ok(metadata)
                    if metadata.is_file()
                        && metadata.len() > 0
                        && metadata.len() <= MAX_FILE_BYTES.min(self.max_bytes) =>
                {
                    return Ok(Some(state));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        Ok(None)
    }

    // Explicit retry of disk-only recoveries, bounded per request. Never invokes inference.
    pub fn retry_recoveries(&self, skip: &[String]) -> io::Result<()> {
        for (stem, entry) in self
            .entries()?
            .into_iter()
            .filter(|(stem, entry)| entry.flac.is_none() && !skip.contains(stem))
            .take(20)
        {
            let Some(recovery) = entry.recovery else {
                continue;
            };
            let Some(wav) = self.read(&recovery.path)? else {
                continue;
            };
            let Some((preview, backend, digest)) = parse_stem(&stem) else {
                continue;
            };
            if let Err(error) = self.insert(
                &stem,
                &wav,
                &[
                    ("TEXT_PREVIEW", preview),
                    ("BACKEND", backend),
                    ("CACHE_KEY", digest),
                ],
            ) {
                tracing::warn!(%error, "TTS recovery compression failed");
            }
        }
        Ok(())
    }

    fn flac_path(&self, stem: &str) -> PathBuf {
        self.directory.join(format!("{stem}.flac"))
    }
    fn recovery_path(&self, stem: &str) -> PathBuf {
        self.recovery.join(format!("{stem}.wav"))
    }

    fn prune(&self, protected: Option<&str>) -> io::Result<()> {
        self.clean_parts(false)?;
        let mut entries: Vec<_> = self.entries()?.into_iter().collect();
        entries.sort_by(|(left_key, left), (right_key, right)| {
            left.last_used()
                .cmp(&right.last_used())
                .then_with(|| left_key.cmp(right_key))
        });
        let mut bytes: u64 = entries.iter().map(|(_, entry)| entry.bytes()).sum();
        let mut remaining = entries.len();
        for (stem, entry) in entries {
            if protected == Some(stem.as_str()) {
                continue;
            }
            let oversized = entry
                .files()
                .any(|file| file.bytes > MAX_FILE_BYTES.min(self.max_bytes));
            if !oversized && bytes <= self.max_bytes && remaining <= MAX_ENTRIES {
                continue;
            }
            for file in entry.files() {
                remove_if_present(&file.path)?;
            }
            bytes = bytes.saturating_sub(entry.bytes());
            remaining -= 1;
        }
        Ok(())
    }
}

fn parse_stem(stem: &str) -> Option<(&str, &str, &str)> {
    let (label, digest) = stem.rsplit_once('_')?;
    let (prefix, backend) = label.rsplit_once('_')?;
    (matches!(backend, "qwen" | "espeak")
        && !prefix.is_empty()
        && prefix.len() <= 48
        && prefix.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
        && valid_cache_digest(digest.as_bytes()))
    .then_some((prefix, backend, digest))
}

fn is_temporary_filename(name: &str) -> bool {
    let Some(stem) = name
        .strip_prefix(".tts-")
        .and_then(|name| name.strip_suffix(".part"))
    else {
        return false;
    };
    let parts: Vec<_> = stem.split('-').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
}

fn touch(path: &Path) {
    if let Ok(file) = OpenOptions::new().write(true).open(path) {
        let _ = file.set_modified(SystemTime::now());
    }
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    // Never follow or delete a symlink or a non-file object.
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() => fs::remove_file(path),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::encode_native_tts_waveform;

    fn fixture() -> (PathBuf, String, Vec<u8>) {
        let directory = std::env::temp_dir().join(format!(
            "zipeek-cache-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ));
        (
            directory,
            format!("你好_qwen_{}", "a".repeat(64)),
            encode_native_tts_waveform(&vec![0.2; 5000], 24_000).unwrap(),
        )
    }

    fn open(directory: &Path, max_bytes: u64) -> DiskCache {
        DiskCache::open(DiskConfig {
            directory: directory.to_owned(),
            max_bytes,
        })
        .unwrap()
    }

    #[test]
    fn persistent_recording_survives_restart_and_decoder_failure() {
        let (directory, stem, wav) = fixture();
        let cache = open(&directory, 1024 * 1024);
        cache.insert(&stem, &wav, &[]).unwrap();
        assert!(cache.recovery_path(&stem).is_file());
        // Simulate the encoder/decoder incompatibility reported by the user.
        fs::write(cache.flac_path(&stem), b"fLaC").unwrap();
        drop(cache);
        let cache = open(&directory, 1024 * 1024);
        let hit = cache.get_by_digest(&"a".repeat(64)).unwrap().unwrap();
        assert_eq!(hit.wav, wav);
        assert!(matches!(hit.state, PersistenceState::Recovery(_)));
        assert_eq!(cache.status().unwrap().recovery_entries, 1);
        assert_eq!(cache.list().unwrap()[0].key, "a".repeat(64));
        fs::write(directory.join("unrelated.flac"), b"keep").unwrap();
        cache.clear().unwrap();
        assert_eq!(cache.status().unwrap().entries, 0);
        assert!(directory.join("unrelated.flac").exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn flac_publish_failure_keeps_original_wav_across_reopen() {
        let (directory, stem, wav) = fixture();
        let cache = open(&directory, 1024 * 1024);
        fs::create_dir(cache.flac_path(&stem)).unwrap();
        assert!(matches!(
            cache.insert(&stem, &wav, &[]).unwrap(),
            PersistenceState::Recovery(_)
        ));
        drop(cache);
        let cache = open(&directory, 1024 * 1024);
        assert_eq!(cache.list().unwrap().len(), 1);
        assert_eq!(cache.get(&stem).unwrap().unwrap().wav, wav);
        cache.clear().unwrap();
        assert!(cache.flac_path(&stem).is_dir());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn adopts_old_names_and_retains_disk_audio() {
        let (directory, stem, wav) = fixture();
        let cache = open(&directory, 1024 * 1024);
        cache.insert(&stem, &wav, &[]).unwrap();
        fs::rename(
            cache.flac_path(&stem),
            directory.join(format!("tts-{stem}.flac")),
        )
        .unwrap();
        drop(cache);
        let cache = open(&directory, 1024 * 1024);
        assert!(cache.flac_path(&stem).is_file());
        assert_eq!(cache.get(&stem).unwrap().unwrap().wav, wav);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn evicts_complete_recordings_not_unrelated_files() {
        let (directory, stem, wav) = fixture();
        let cache = open(&directory, wav.len() as u64 + 4096);
        cache.insert(&stem, &wav, &[]).unwrap();
        let other = format!("乙_qwen_{}", "b".repeat(64));
        cache.insert(&other, &wav, &[]).unwrap();
        assert!(cache.get(&stem).unwrap().is_none());
        assert_eq!(cache.get(&other).unwrap().unwrap().wav, wav);
        fs::remove_dir_all(directory).unwrap();
    }
}
