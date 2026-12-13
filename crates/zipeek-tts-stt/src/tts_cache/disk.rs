#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime},
};

use crate::audio_codec::{decode_cache_flac, encode_cache_flac};

use super::config::DiskConfig;
use zipeek_tts_stt_client::cache_protocol::DiskCacheStatus;

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct DiskCache {
    directory: PathBuf,
    max_bytes: u64,
}

fn stage_error(stage: &str, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{stage}: {error}"))
}

struct Entry {
    path: PathBuf,
    bytes: u64,
    last_used: SystemTime,
}

impl DiskCache {
    pub fn open(config: DiskConfig) -> io::Result<Self> {
        let mut builder = fs::DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        {
            builder.mode(0o700);
        }
        builder.create(&config.directory)?;
        let cache = Self {
            directory: config.directory.canonicalize()?,
            max_bytes: config.max_bytes,
        };
        cache.prune(None)?;
        tracing::info!(
            directory = %cache.directory.display(),
            max_bytes = cache.max_bytes,
            max_entries = MAX_ENTRIES,
            "persistent TTS cache ready"
        );
        Ok(cache)
    }

    pub fn status(&self) -> io::Result<DiskCacheStatus> {
        let mut entries = 0u32;
        let mut bytes = 0u64;
        for item in fs::read_dir(&self.directory)? {
            let item = item?;
            if !item.file_type()?.is_file()
                || !item.file_name().to_str().is_some_and(is_cache_filename)
            {
                continue;
            }
            entries = entries.saturating_add(1);
            bytes = bytes.saturating_add(item.metadata()?.len());
        }
        Ok(DiskCacheStatus {
            directory: self.directory.to_string_lossy().into_owned(),
            entries,
            bytes,
            max_bytes: self.max_bytes,
        })
    }

    pub fn clear(&self) -> io::Result<()> {
        for item in fs::read_dir(&self.directory)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            if item
                .file_name()
                .to_str()
                .is_some_and(|name| is_cache_filename(name) || is_temporary_filename(name))
            {
                remove_if_present(&item.path())?;
            }
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> io::Result<Option<Vec<u8>>> {
        let path = self.path(key);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        };
        if !metadata.is_file() || metadata.len() > MAX_FILE_BYTES || metadata.len() > self.max_bytes
        {
            if metadata.is_file() {
                fs::remove_file(&path)?;
            }
            return Ok(None);
        }
        let mut file = OpenOptions::new().read(true).write(true).open(&path)?;
        let mut flac = Vec::with_capacity(metadata.len() as usize);
        (&mut file)
            .take(MAX_FILE_BYTES + 1)
            .read_to_end(&mut flac)?;
        let valid = decode_cache_flac(&flac);
        match valid {
            Ok(wav) => {
                if let Err(error) = file.set_modified(SystemTime::now()) {
                    tracing::debug!(%error, "could not refresh TTS cache entry recency");
                }
                Ok(Some(wav))
            }
            Err(error) => {
                drop(file);
                tracing::warn!(%error, "discarding invalid TTS cache entry");
                fs::remove_file(&path)?;
                Ok(None)
            }
        }
    }

    pub fn insert(&self, key: &str, wav: &[u8], tags: &[(&str, &str)]) -> io::Result<()> {
        let flac = encode_cache_flac(wav, tags).map_err(io::Error::other)?;
        let bytes = flac.len() as u64;
        if bytes > self.max_bytes || bytes > MAX_FILE_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "Encoded FLAC exceeds disk cache file or byte limit"));
        }
        let path = self.path(key);
        let temporary = self.directory.join(format!(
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
        {
            options.mode(0o600);
        }
        let mut file = options.open(&temporary).map_err(|error| stage_error("create temporary FLAC", error))?;
        let written = file.write_all(&flac).map_err(|error| stage_error("write FLAC", error))
            .and_then(|()| file.sync_all().map_err(|error| stage_error("sync FLAC", error)));
        drop(file);
        let result = written.and_then(|()| fs::rename(&temporary, &path).map_err(|error| stage_error("publish FLAC", error)));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        self.prune(Some(&path)).map_err(|error| stage_error("prune disk cache", error))?;
        tracing::info!(bytes, "TTS audio persisted");
        Ok(())
    }

    pub fn contains(&self, key: &str) -> io::Result<bool> {
        match fs::symlink_metadata(self.path(key)) {
            Ok(metadata) => Ok(metadata.is_file() && metadata.len() > 0 && metadata.len() <= MAX_FILE_BYTES && metadata.len() <= self.max_bytes),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error),
        }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.directory.join(format!("{key}.flac"))
    }

    fn prune(&self, protected: Option<&Path>) -> io::Result<()> {
        let mut entries = Vec::new();
        let mut bytes = 0u64;
        for item in fs::read_dir(&self.directory)? {
            let item = item?;
            if !item.file_type()?.is_file() {
                continue;
            }
            let name = item.file_name();
            let Some(name) = name.to_str() else { continue };
            let metadata = item.metadata()?;
            if is_temporary_filename(name) {
                if metadata
                    .modified()
                    .ok()
                    .and_then(|modified| modified.elapsed().ok())
                    .is_some_and(|age| age > Duration::from_secs(86_400))
                {
                    remove_if_present(&item.path())?;
                }
                continue;
            }
            if !is_cache_filename(name) {
                continue;
            }
            if metadata.len() > MAX_FILE_BYTES || metadata.len() > self.max_bytes {
                remove_if_present(&item.path())?;
                continue;
            }
            bytes = bytes.saturating_add(metadata.len());
            entries.push(Entry {
                path: item.path(),
                bytes: metadata.len(),
                last_used: metadata.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            });
        }
        entries.sort_by(|left, right| {
            left.last_used
                .cmp(&right.last_used)
                .then_with(|| left.path.cmp(&right.path))
        });
        let mut remaining = entries.len();
        let mut evicted = 0usize;
        for entry in entries {
            if bytes <= self.max_bytes && remaining <= MAX_ENTRIES {
                break;
            }
            if protected == Some(entry.path.as_path()) {
                continue;
            }
            remove_if_present(&entry.path)?;
            bytes = bytes.saturating_sub(entry.bytes);
            remaining -= 1;
            evicted += 1;
        }
        if evicted > 0 {
            tracing::info!(evicted, remaining, bytes, "TTS cache entries evicted");
        }
        Ok(())
    }
}

fn is_cache_filename(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".flac") else {
        return false;
    };
    let Some((label, digest)) = stem.rsplit_once('_') else {
        return false;
    };
    let Some((prefix, backend)) = label
        .strip_prefix("tts-")
        .and_then(|label| label.rsplit_once('_'))
    else {
        return false;
    };
    matches!(backend, "qwen" | "espeak")
        && !prefix.is_empty()
        && prefix.len() <= 48
        && prefix.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
        && is_digest(digest)
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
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

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::*;
    use crate::speech::encode_native_tts_waveform;

    fn directory() -> PathBuf {
        env::temp_dir().join(format!(
            "zipeek-tts-cache-test-{}-{}",
            std::process::id(),
            TEMP_SEQUENCE.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn open(directory: &Path, max_bytes: u64) -> DiskCache {
        DiskCache::open(DiskConfig {
            directory: directory.to_owned(),
            max_bytes,
        })
        .unwrap()
    }

    #[test]
    fn clears_only_owned_flac_files() {
        let directory = directory();
        let cache = open(&directory, 8192);
        let stem = format!("tts-隆重_qwen_{}", "a".repeat(64));
        let wav = encode_native_tts_waveform(&[0.2, -0.2], 24_000).unwrap();
        cache.insert(&stem, &wav, &[("TEXT", "隆重")]).unwrap();
        assert_eq!(cache.get(&stem).unwrap(), Some(wav));
        fs::write(directory.join("unrelated.flac"), b"keep").unwrap();
        fs::write(directory.join(format!("{stem}.wav")), b"old").unwrap();
        fs::create_dir(directory.join("nested")).unwrap();
        assert_eq!(cache.status().unwrap().entries, 1);
        cache.clear().unwrap();
        assert_eq!(cache.status().unwrap().entries, 0);
        assert!(directory.join("unrelated.flac").exists());
        assert!(directory.join(format!("{stem}.wav")).exists());
        assert!(directory.join("nested").is_dir());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn persists_across_reopen_and_discards_truncated_entries() {
        let directory = directory();
        let key = format!("tts-你好_qwen_{}", "a".repeat(64));
        let wav = encode_native_tts_waveform(&[0.2, -0.2], 24_000).unwrap();
        open(&directory, 8192).insert(&key, &wav, &[]).unwrap();
        let cache = open(&directory, 8192);
        assert_eq!(cache.get(&key).unwrap(), Some(wav));
        fs::write(cache.path(&key), b"fLaC").unwrap();
        assert_eq!(cache.get(&key).unwrap(), None);
        assert!(!cache.path(&key).exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn evicts_old_entries_without_touching_unrelated_files() {
        let directory = directory();
        let wav = encode_native_tts_waveform(&[0.2, -0.2], 24_000).unwrap();
        let size = encode_cache_flac(&wav, &[]).unwrap().len() as u64;
        let cache = open(&directory, size);
        let first = format!("tts-甲_qwen_{}", "a".repeat(64));
        let second = format!("tts-乙_qwen_{}", "b".repeat(64));
        fs::write(directory.join("unrelated.flac"), b"keep").unwrap();
        cache.insert(&first, &wav, &[]).unwrap();
        cache.insert(&second, &wav, &[]).unwrap();
        assert_eq!(cache.get(&first).unwrap(), None);
        assert_eq!(cache.get(&second).unwrap(), Some(wav));
        assert_eq!(fs::read(directory.join("unrelated.flac")).unwrap(), b"keep");
        fs::remove_dir_all(directory).unwrap();
    }
}
