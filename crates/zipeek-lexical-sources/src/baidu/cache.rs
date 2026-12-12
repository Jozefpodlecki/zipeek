use std::io::ErrorKind;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{dto::RawResponse, projection::project_response};
use crate::{Evidence, LookupOrigin, Provider, SourceError, hex};

const CACHE_VERSION: u32 = 1;
const MAX_CACHE_BYTES: u64 = 8 * 1024 * 1024;
pub const CACHE_TTL_SECONDS: u64 = 30 * 24 * 60 * 60;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CacheEnvelope {
    version: u32,
    provider: Provider,
    query: String,
    fetched_at_unix_seconds: u64,
    response: RawResponse,
}

impl CacheEnvelope {
    pub fn new(query: &str, fetched_at_unix_seconds: u64, response: RawResponse) -> Self {
        Self {
            version: CACHE_VERSION,
            provider: Provider::BaiduHanyu,
            query: query.to_owned(),
            fetched_at_unix_seconds,
            response,
        }
    }
}

pub fn unix_seconds() -> Result<u64, SourceError> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|error| SourceError::InvalidData(error.to_string()))
}

pub fn cache_path(root: &Path, query: &str) -> PathBuf {
    root.join(format!("{}.json", hex(&Sha256::digest(query.as_bytes()))))
}

pub async fn load_cached(path: PathBuf, query: String) -> Result<Option<Evidence>, SourceError> {
    tokio::task::spawn_blocking(move || read_cache(&path, &query, unix_seconds()?))
        .await
        .map_err(|error| SourceError::Worker(error.to_string()))?
}

pub fn read_cache(path: &Path, query: &str, now: u64) -> Result<Option<Evidence>, SourceError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut bytes = Vec::new();
    file.take(MAX_CACHE_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_CACHE_BYTES {
        return Err(SourceError::Limit("Baidu cache record"));
    }
    let envelope: CacheEnvelope = serde_json::from_slice(&bytes)?;
    if envelope.version != CACHE_VERSION
        || envelope.provider != Provider::BaiduHanyu
        || envelope.query != query
        || envelope.fetched_at_unix_seconds > now
    {
        return Err(SourceError::InvalidData(
            "Baidu cache identity or timestamp mismatch".into(),
        ));
    }
    if now - envelope.fetched_at_unix_seconds >= CACHE_TTL_SECONDS {
        return Ok(None);
    }
    project_response(
        &envelope.response,
        query,
        envelope.fetched_at_unix_seconds,
        LookupOrigin::Cache,
    )
    .map(Some)
}

pub fn store_cache(path: &Path, envelope: &CacheEnvelope) -> Result<(), SourceError> {
    let root = path
        .parent()
        .ok_or_else(|| SourceError::InvalidData("cache path has no parent".into()))?;
    fs::create_dir_all(root)?;
    let bytes = serde_json::to_vec(envelope)?;
    if bytes.len() as u64 > MAX_CACHE_BYTES {
        return Err(SourceError::Limit("Baidu cache record"));
    }
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| SourceError::InvalidData(error.to_string()))?
        .as_nanos();
    let temporary = root.join(format!(".writing-{}-{nonce}", std::process::id()));
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)?;
    let written = (|| -> Result<(), SourceError> {
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&temporary, path)?;
        Ok(())
    })();
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}
