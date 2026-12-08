use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use sha2::{Digest, Sha256};

use crate::SourceError;

pub const SHARDS: usize = 256;
pub const POINTER_BYTES: usize = 20;
pub const MAX_SHARD_BYTES: u64 = 32 * 1024 * 1024;

pub fn key_for(word: &str) -> [u8; 8] {
    let digest = Sha256::digest(word.as_bytes());
    let mut key = [0; 8];
    key.copy_from_slice(&digest[..8]);
    key
}

pub fn shard_path(root: &Path, shard: usize) -> PathBuf {
    root.join(format!("{shard:02x}.idx"))
}

pub fn sort_shard(path: &Path) -> Result<(), SourceError> {
    let file = File::open(path)?;
    let length = file.metadata()?.len();
    if length > MAX_SHARD_BYTES || length % POINTER_BYTES as u64 != 0 {
        return Err(SourceError::Limit("Kaikki index shard"));
    }
    let mut reader = BufReader::new(file);
    let mut rows = Vec::with_capacity((length / POINTER_BYTES as u64) as usize);
    for _ in 0..length / POINTER_BYTES as u64 {
        let mut row = [0_u8; POINTER_BYTES];
        reader.read_exact(&mut row)?;
        rows.push(row);
    }
    drop(reader);
    rows.sort_unstable();
    let mut writer = BufWriter::new(File::create(path)?);
    for row in rows {
        writer.write_all(&row)?;
    }
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok(())
}

pub struct Pointer {
    pub key: [u8; 8],
    pub offset: u64,
    pub length: u32,
}

pub fn read_pointer(file: &mut File, position: u64) -> Result<Pointer, SourceError> {
    file.seek(SeekFrom::Start(position * POINTER_BYTES as u64))?;
    let mut key = [0; 8];
    let mut offset = [0; 8];
    let mut length = [0; 4];
    file.read_exact(&mut key)?;
    file.read_exact(&mut offset)?;
    file.read_exact(&mut length)?;
    Ok(Pointer {
        key,
        offset: u64::from_be_bytes(offset),
        length: u32::from_be_bytes(length),
    })
}
