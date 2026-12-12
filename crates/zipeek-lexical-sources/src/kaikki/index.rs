use std::io::ErrorKind;
use std::{
    fs::{self, File, Metadata, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Read, Write},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{
    dto::IndexRecord,
    pointer::{MAX_SHARD_BYTES, POINTER_BYTES, SHARDS, key_for, shard_path, sort_shard},
    reader::{self, MAX_LINE_BYTES},
};
use crate::{Evidence, SourceError, hex};

const VERSION: u32 = 1;
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct SourceStamp {
    path: PathBuf,
    bytes: u64,
    modified_seconds: u64,
    modified_nanos: u32,
}

impl SourceStamp {
    fn read(path: &Path) -> Result<Self, SourceError> {
        let path = fs::canonicalize(path).map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                SourceError::MissingSource
            } else {
                error.into()
            }
        })?;
        Self::from_metadata(path.clone(), &fs::metadata(&path)?)
    }

    fn from_metadata(path: PathBuf, metadata: &Metadata) -> Result<Self, SourceError> {
        if !metadata.is_file() {
            return Err(SourceError::MissingSource);
        }
        let modified = metadata
            .modified()?
            .duration_since(UNIX_EPOCH)
            .map_err(|error| SourceError::InvalidData(error.to_string()))?;
        Ok(Self {
            path,
            bytes: metadata.len(),
            modified_seconds: modified.as_secs(),
            modified_nanos: modified.subsec_nanos(),
        })
    }

    fn check(&self, file: &File) -> Result<(), SourceError> {
        if Self::read(&self.path)? != *self
            || Self::from_metadata(self.path.clone(), &file.metadata()?)? != *self
        {
            return Err(SourceError::SourceChanged);
        }
        Ok(())
    }

    fn directory(&self, root: &Path) -> Result<PathBuf, SourceError> {
        let key = hex(&Sha256::digest(serde_json::to_vec(&(VERSION, self))?));
        Ok(root.join(key))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IndexManifest {
    version: u32,
    source: SourceStamp,
    pub source_sha256: String,
    pub source_bytes: u64,
    pub records: u64,
    pub indexed_records: u64,
    pub pointers: u64,
    pub alias_pointers: u64,
    pub index_bytes: u64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum IndexStatus {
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
        manifest: IndexManifest,
    },
}

pub struct KaikkiIndex {
    directory: PathBuf,
    manifest: IndexManifest,
}

impl KaikkiIndex {
    pub fn manifest(&self) -> &IndexManifest {
        &self.manifest
    }

    pub fn status(source: &Path, root: &Path) -> Result<IndexStatus, SourceError> {
        match Self::open(source, root) {
            Ok(index) => Ok(IndexStatus::Ready {
                manifest: index.manifest,
            }),
            Err(SourceError::MissingSource) => Ok(IndexStatus::Unavailable),
            Err(SourceError::MissingIndex) => Ok(IndexStatus::Unindexed {
                source_bytes: SourceStamp::read(source)?.bytes,
            }),
            Err(error) => Err(error),
        }
    }

    pub fn open(source: &Path, root: &Path) -> Result<Self, SourceError> {
        let stamp = SourceStamp::read(source)?;
        let directory = stamp.directory(root)?;
        let manifest_file = File::open(directory.join("manifest.json")).map_err(|error| {
            if error.kind() == ErrorKind::NotFound {
                SourceError::MissingIndex
            } else {
                error.into()
            }
        })?;
        let mut bytes = Vec::new();
        manifest_file
            .take(MAX_MANIFEST_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_MANIFEST_BYTES {
            return Err(SourceError::Limit("Kaikki manifest"));
        }
        let manifest: IndexManifest = serde_json::from_slice(&bytes)?;
        if manifest.version != VERSION
            || manifest.source != stamp
            || manifest.source_bytes != stamp.bytes
        {
            return Err(SourceError::SourceChanged);
        }
        Ok(Self {
            directory,
            manifest,
        })
    }

    pub fn open_or_build(
        source: &Path,
        root: &Path,
        progress: &AtomicU64,
    ) -> Result<Self, SourceError> {
        match Self::open(source, root) {
            Ok(index) => return Ok(index),
            Err(SourceError::MissingIndex) => {}
            Err(error) => return Err(error),
        }
        fs::create_dir_all(root)?;
        let lock = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(root.join("index.lock"))?;
        lock.try_lock().map_err(|_| SourceError::Busy)?;
        match Self::open(source, root) {
            Ok(index) => return Ok(index),
            Err(SourceError::MissingIndex) => {}
            Err(error) => return Err(error),
        }
        let stamp = SourceStamp::read(source)?;
        let directory = stamp.directory(root)?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| SourceError::InvalidData(error.to_string()))?
            .as_nanos();
        let stage = root.join(format!(".building-{}-{nonce}", std::process::id()));
        fs::create_dir(&stage)?;
        let mut cleanup = StageCleanup(Some(stage.clone()));
        let manifest = build(&stamp, &stage, progress)?;
        let mut file = File::create(stage.join("manifest.json"))?;
        serde_json::to_writer_pretty(&mut file, &manifest)?;
        file.sync_all()?;
        drop(file);
        if SourceStamp::read(source)? != stamp {
            return Err(SourceError::SourceChanged);
        }
        fs::rename(&stage, &directory)?;
        cleanup.0 = None;
        Ok(Self {
            directory,
            manifest,
        })
    }

    pub fn lookup(&self, query: &str) -> Result<Evidence, SourceError> {
        let query = crate::validated_query(query)?;
        let mut source = File::open(&self.manifest.source.path)?;
        self.manifest.source.check(&source)?;
        let result = reader::lookup(
            &self.directory,
            &mut source,
            self.manifest.source_bytes,
            &self.manifest.source_sha256,
            query,
        )?;
        self.manifest.source.check(&source)?;
        Ok(result)
    }
}

fn build(
    stamp: &SourceStamp,
    stage: &Path,
    progress: &AtomicU64,
) -> Result<IndexManifest, SourceError> {
    let source = File::open(&stamp.path)?;
    stamp.check(&source)?;
    let mut reader = BufReader::with_capacity(256 * 1024, source);
    let mut writers = (0..SHARDS)
        .map(|shard| {
            File::create(shard_path(stage, shard))
                .map(|file| BufWriter::with_capacity(16 * 1024, file))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut digest = Sha256::new();
    let mut line = Vec::new();
    let mut offset = 0_u64;
    let mut records = 0_u64;
    let mut indexed_records = 0_u64;
    let mut pointers = 0_u64;
    let mut alias_pointers = 0_u64;
    let mut shard_sizes = [0_u64; SHARDS];
    loop {
        line.clear();
        let length = reader
            .by_ref()
            .take((MAX_LINE_BYTES + 1) as u64)
            .read_until(b'\n', &mut line)?;
        if length == 0 {
            break;
        }
        if length > MAX_LINE_BYTES {
            return Err(SourceError::Limit("Kaikki JSONL line"));
        }
        digest.update(&line);
        if !line.iter().all(u8::is_ascii_whitespace) {
            records += 1;
            let record: IndexRecord = serde_json::from_slice(&line).map_err(|error| {
                SourceError::InvalidData(format!("Kaikki record {records}, byte {offset}: {error}"))
            })?;
            if record.eligible() {
                let keys = record.keys();
                if !keys.is_empty() {
                    indexed_records += 1;
                }
                for key in keys {
                    let hash = key_for(key);
                    let shard = hash[0] as usize;
                    shard_sizes[shard] += POINTER_BYTES as u64;
                    if shard_sizes[shard] > MAX_SHARD_BYTES {
                        return Err(SourceError::Limit("Kaikki index shard"));
                    }
                    writers[shard].write_all(&hash)?;
                    writers[shard].write_all(&offset.to_be_bytes())?;
                    writers[shard].write_all(&(length as u32).to_be_bytes())?;
                    pointers += 1;
                    if key != record.word.as_str() {
                        alias_pointers += 1;
                    }
                }
            }
        }
        offset += length as u64;
        progress.store(offset, Ordering::Relaxed);
    }
    stamp.check(reader.get_ref())?;
    if offset != stamp.bytes {
        return Err(SourceError::SourceChanged);
    }
    for mut writer in writers {
        writer.flush()?;
    }
    for shard in 0..SHARDS {
        sort_shard(&shard_path(stage, shard))?;
    }
    Ok(IndexManifest {
        version: VERSION,
        source: stamp.clone(),
        source_sha256: hex(&digest.finalize()),
        source_bytes: offset,
        records,
        indexed_records,
        pointers,
        alias_pointers,
        index_bytes: pointers * POINTER_BYTES as u64,
    })
}

struct StageCleanup(Option<PathBuf>);

impl Drop for StageCleanup {
    fn drop(&mut self) {
        if let Some(path) = &self.0 {
            let _ = fs::remove_dir_all(path);
        }
    }
}
