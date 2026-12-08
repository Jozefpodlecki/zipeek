use std::{
    collections::BTreeSet,
    fs::File,
    io::{Read, Seek, SeekFrom},
    path::Path,
};

use super::{
    dto::{IndexRecord, RecordDto},
    pointer::{MAX_SHARD_BYTES, POINTER_BYTES, key_for, read_pointer, shard_path},
    projection::project,
};
use crate::{Evidence, EvidenceEntry, LookupOrigin, Provider, SourceError};

pub const MAX_LINE_BYTES: usize = 8 * 1024 * 1024;
const MAX_LOOKUP_BYTES: u64 = 32 * 1024 * 1024;
const MAX_MATCHES: usize = 256;

pub fn lookup(
    directory: &Path,
    source: &mut File,
    source_bytes: u64,
    source_sha256: &str,
    query: &str,
) -> Result<Evidence, SourceError> {
    let key = key_for(query);
    let mut shard = File::open(shard_path(directory, key[0] as usize))?;
    let bytes = shard.metadata()?.len();
    if bytes % POINTER_BYTES as u64 != 0 || bytes > MAX_SHARD_BYTES {
        return Err(SourceError::InvalidData(
            "invalid Kaikki index shard length".into(),
        ));
    }
    let count = bytes / POINTER_BYTES as u64;
    let mut low = 0;
    let mut high = count;
    while low < high {
        let middle = low + (high - low) / 2;
        let pointer = read_pointer(&mut shard, middle)?;
        if pointer.key < key {
            low = middle + 1;
        } else {
            high = middle;
        }
    }
    let mut result = Evidence::new(Provider::Kaikki, query, LookupOrigin::LocalIndex);
    result.source_sha256 = Some(source_sha256.to_owned());
    let mut seen = BTreeSet::new();
    let mut read_bytes = 0_u64;
    let mut line = Vec::new();
    for position in low..count {
        let pointer = read_pointer(&mut shard, position)?;
        if pointer.key != key {
            break;
        }
        if position - low >= MAX_MATCHES as u64 {
            result.truncated = true;
            break;
        }
        if !seen.insert(pointer.offset) {
            continue;
        }
        let length = u64::from(pointer.length);
        if length == 0
            || length > MAX_LINE_BYTES as u64
            || pointer
                .offset
                .checked_add(length)
                .is_none_or(|end| end > source_bytes)
        {
            return Err(SourceError::InvalidData(
                "invalid Kaikki source offset".into(),
            ));
        }
        read_bytes += length;
        if read_bytes > MAX_LOOKUP_BYTES {
            result.truncated = true;
            break;
        }
        source.seek(SeekFrom::Start(pointer.offset))?;
        line.resize(pointer.length as usize, 0);
        source.read_exact(&mut line)?;
        let header: IndexRecord = serde_json::from_slice(&line)?;
        if !header.eligible() || !header.keys().contains(query) {
            continue;
        }
        let record: RecordDto = serde_json::from_slice(&line)?;
        let entry = project(&record, query, pointer.offset)?;
        if let Some(entry) = entry {
            if entry.projection_truncated {
                result.truncated = true;
            }
            if !result.push(EvidenceEntry::Kaikki(entry))? {
                break;
            }
        }
    }
    Ok(result)
}
