use std::{
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime},
};

use crate::speech::finalize_synthesis_wav;

use super::config::DiskConfig;

const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
const MAX_ENTRIES: usize = 4096;
static TEMP_SEQUENCE: AtomicU64 = AtomicU64::new(0);

pub struct DiskCache {
    directory: PathBuf,
    max_bytes: u64,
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
            use std::os::unix::fs::DirBuilderExt;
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
        let mut wav = Vec::with_capacity(metadata.len() as usize);
        (&mut file).take(MAX_FILE_BYTES + 1).read_to_end(&mut wav)?;
        let valid = validate(wav);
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

    pub fn insert(&self, key: &str, wav: &[u8]) -> io::Result<()> {
        let bytes = wav.len() as u64;
        if bytes > self.max_bytes || bytes > MAX_FILE_BYTES {
            return Ok(());
        }
        validate(wav.to_vec())?;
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
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&temporary)?;
        let written = file.write_all(wav).and_then(|()| file.sync_all());
        drop(file);
        let result = written.and_then(|()| fs::rename(&temporary, &path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result?;
        self.prune(Some(&path))?;
        tracing::info!(bytes, "TTS audio persisted");
        Ok(())
    }

    fn path(&self, key: &str) -> PathBuf {
        self.directory.join(format!("{key}.wav"))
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
            if name.starts_with(".tts-") && name.ends_with(".part") {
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
    name.strip_suffix(".wav").is_some_and(|digest| {
        digest.len() == 64
            && digest
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

fn validate(wav: Vec<u8>) -> io::Result<Vec<u8>> {
    let invalid = || io::Error::new(io::ErrorKind::InvalidData, "invalid cached PCM16 WAV");
    if wav.len() < 46 || wav.len() as u64 > MAX_FILE_BYTES {
        return Err(invalid());
    }
    let riff_len = u32::from_le_bytes(wav[4..8].try_into().map_err(|_| invalid())?) as usize;
    let data_len = u32::from_le_bytes(wav[40..44].try_into().map_err(|_| invalid())?) as usize;
    if riff_len != wav.len() - 8 || data_len != wav.len() - 44 {
        return Err(invalid());
    }
    finalize_synthesis_wav(wav).map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::speech::encode_native_tts_waveform;

    fn directory() -> PathBuf {
        std::env::temp_dir().join(format!(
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
    fn persists_across_reopen_and_discards_truncated_entries() {
        let directory = directory();
        let key = "a".repeat(64);
        let wav = encode_native_tts_waveform(&[0.2, -0.2], 24_000).unwrap();
        open(&directory, 1024).insert(&key, &wav).unwrap();
        let cache = open(&directory, 1024);
        assert_eq!(cache.get(&key).unwrap(), Some(wav.clone()));
        fs::write(cache.path(&key), &wav[..wav.len() - 1]).unwrap();
        assert_eq!(cache.get(&key).unwrap(), None);
        assert!(!cache.path(&key).exists());
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn evicts_old_entries_without_touching_unrelated_files() {
        let directory = directory();
        let wav = encode_native_tts_waveform(&[0.2, -0.2], 24_000).unwrap();
        let cache = open(&directory, wav.len() as u64);
        let first = "a".repeat(64);
        let second = "b".repeat(64);
        fs::write(directory.join("unrelated.wav"), b"keep").unwrap();
        cache.insert(&first, &wav).unwrap();
        cache.insert(&second, &wav).unwrap();
        assert_eq!(cache.get(&first).unwrap(), None);
        assert_eq!(cache.get(&second).unwrap(), Some(wav));
        assert_eq!(fs::read(directory.join("unrelated.wav")).unwrap(), b"keep");
        fs::remove_dir_all(directory).unwrap();
    }
}
