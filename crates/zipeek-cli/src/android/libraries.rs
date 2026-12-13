use std::{
    collections::BTreeMap,
    fs,
    io::{ErrorKind, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use super::toolchain::TARGET;
use crate::{error::Result, integrity::hash_file};

pub const FILES: [&str; 7] = [
    "libduckdb.so",
    "libc++_shared.so",
    "duckdb.h",
    "duckdb_v2.h",
    "duckdb_extension.h",
    "duckdb_extension_v2.h",
    "duckdb_static_extension.h",
];
const MANIFEST: &str = "android-prepared.json";
const PAGE_ALIGNMENT: u64 = 16 * 1024;
const ELF_HEADER_SIZE: u64 = 64;
const PROGRAM_HEADER_SIZE: u16 = 56;

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Manifest {
    source: String,
    sha256: BTreeMap<String, String>,
}

pub fn directory(root: &Path) -> PathBuf {
    root.join("target/native").join(TARGET).join("duckdb")
}

fn regular_file(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        format!("Cannot inspect Android artifact {}: {error}", path.display())
    })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() || metadata.len() == 0 {
        return Err(format!("Expected nonempty regular Android artifact: {}", path.display()).into());
    }
    Ok(())
}

fn hashes(path: &Path) -> Result<BTreeMap<String, String>> {
    let mut hashes = BTreeMap::new();
    for name in FILES {
        let file = path.join(name);
        regular_file(&file)?;
        if name.ends_with(".so") {
            verify_elf(&file)?;
        }
        let (size, hash) = hash_file(&file)?;
        if size == 0 {
            return Err(format!("Empty native artifact: {}", file.display()).into());
        }
        hashes.insert(name.to_owned(), hash);
    }
    Ok(hashes)
}

fn verify_elf(path: &Path) -> Result<()> {
    let mut file = fs::File::open(path)?;
    let mut header = [0u8; ELF_HEADER_SIZE as usize];
    file.read_exact(&mut header)?;
    if &header[..7] != b"\x7fELF\x02\x01\x01"
        || u16::from_le_bytes([header[16], header[17]]) != 3
        || u16::from_le_bytes([header[18], header[19]]) != 183
    {
        return Err(format!("Expected ELF64 AArch64 shared object: {}", path.display()).into());
    }
    let offset = u64::from_le_bytes(header[32..40].try_into()?);
    let entry_size = u16::from_le_bytes(header[54..56].try_into()?);
    let count = u16::from_le_bytes(header[56..58].try_into()?);
    let length = file.metadata()?.len();
    if entry_size != PROGRAM_HEADER_SIZE
        || count == 0
        || offset < ELF_HEADER_SIZE
        || offset.checked_add(u64::from(entry_size) * u64::from(count)).is_none_or(|end| end > length)
    {
        return Err(format!("Invalid ELF program header table: {}", path.display()).into());
    }
    file.seek(SeekFrom::Start(offset))?;
    let mut loads = 0;
    for _ in 0..count {
        let mut entry = [0u8; PROGRAM_HEADER_SIZE as usize];
        file.read_exact(&mut entry)?;
        if u32::from_le_bytes(entry[..4].try_into()?) != 1 {
            continue;
        }
        loads += 1;
        let file_offset = u64::from_le_bytes(entry[8..16].try_into()?);
        let address = u64::from_le_bytes(entry[16..24].try_into()?);
        let file_size = u64::from_le_bytes(entry[32..40].try_into()?);
        let memory_size = u64::from_le_bytes(entry[40..48].try_into()?);
        let alignment = u64::from_le_bytes(entry[48..56].try_into()?);
        if alignment < PAGE_ALIGNMENT
            || !alignment.is_power_of_two()
            || file_offset % alignment != address % alignment
        {
            return Err(format!("Invalid 16 KiB LOAD alignment: {}", path.display()).into());
        }
        if file_size > memory_size
            || file_offset.checked_add(file_size).is_none_or(|end| end > length)
        {
            return Err(format!("Invalid ELF LOAD segment bounds: {}", path.display()).into());
        }
    }
    if loads == 0 {
        return Err(format!("ELF contains no LOAD segments: {}", path.display()).into());
    }
    Ok(())
}

fn verified_manifest(path: &Path) -> Result<Manifest> {
    let metadata = fs::symlink_metadata(path).map_err(|error| {
        format!("Cannot inspect prepared Android directory {}: {error}; import the verified libraries or run android duckdb build", path.display())
    })?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(format!("Expected a regular Android library directory: {}", path.display()).into());
    }
    let manifest_path = path.join(MANIFEST);
    if !manifest_path.is_file() {
        return Err(format!("No Android preparation manifest at {}; import the verified libraries or run android duckdb build", manifest_path.display()).into());
    }
    regular_file(&manifest_path)?;
    let manifest: Manifest = serde_json::from_slice(&fs::read(manifest_path)?)?;
    if hashes(path)? != manifest.sha256 {
        return Err(format!("Android native artifact hashes differ from the preparation manifest at {}", path.display()).into());
    }
    Ok(manifest)
}

pub fn verify(root: &Path) -> Result<()> {
    let path = directory(root);
    let manifest = verified_manifest(&path)?;
    println!("Verified Android native libraries at {} ({})", path.display(), manifest.source);
    Ok(())
}

pub fn install(root: &Path, source: &Path, provenance: &str) -> Result<()> {
    let sha256 = hashes(source)?;
    let destination = directory(root);
    match fs::symlink_metadata(&destination) {
        Ok(metadata) => {
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                return Err(format!("Expected a regular Android library directory: {}", destination.display()).into());
            }
            if verified_manifest(&destination)?.sha256 == sha256 {
                println!("Reusing verified Android libraries at {}", destination.display());
                return Ok(());
            }
            return Err(format!("Different Android libraries already staged at {}; move that directory aside before replacing", destination.display()).into());
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(error.into()),
    }
    let parent = destination.parent().ok_or("Missing native staging parent")?;
    fs::create_dir_all(parent)?;
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let staging = parent.join(format!("duckdb-staging-{}-{nonce}", process::id()));
    fs::create_dir(&staging)?;
    let result = (|| -> Result<()> {
        for name in FILES {
            fs::copy(source.join(name), staging.join(name))?;
        }
        if hashes(&staging)? != sha256 {
            return Err("Native artifacts changed during staging".into());
        }
        let manifest = Manifest { source: provenance.to_owned(), sha256 };
        fs::write(staging.join(MANIFEST), serde_json::to_vec_pretty(&manifest)?)?;
        fs::rename(&staging, &destination)?;
        Ok(())
    })();
    if result.is_err() {
        if let Err(error) = fs::remove_dir_all(&staging) {
            eprintln!("Could not remove Android staging {}: {error}", staging.display());
        }
    }
    result?;
    verify(root)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn rejects_invalid_elf_and_accepts_aligned_aarch64() -> Result<()> {
        let nonce = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        let path = env::temp_dir().join(format!("zipeek-android-elf-{}-{nonce}", process::id()));
        let mut bytes = [0u8; 120];
        bytes[..7].copy_from_slice(b"\x7fELF\x02\x01\x01");
        bytes[16..18].copy_from_slice(&3u16.to_le_bytes());
        bytes[18..20].copy_from_slice(&183u16.to_le_bytes());
        bytes[32..40].copy_from_slice(&64u64.to_le_bytes());
        bytes[54..56].copy_from_slice(&56u16.to_le_bytes());
        bytes[56..58].copy_from_slice(&1u16.to_le_bytes());
        bytes[64..68].copy_from_slice(&1u32.to_le_bytes());
        bytes[96..104].copy_from_slice(&120u64.to_le_bytes());
        bytes[104..112].copy_from_slice(&120u64.to_le_bytes());
        bytes[112..120].copy_from_slice(&16384u64.to_le_bytes());
        fs::write(&path, bytes)?;
        let valid = verify_elf(&path).is_ok();
        bytes[112..120].copy_from_slice(&4096u64.to_le_bytes());
        fs::write(&path, bytes)?;
        let misaligned = verify_elf(&path).is_err();
        bytes[112..120].copy_from_slice(&16384u64.to_le_bytes());
        bytes[96..104].copy_from_slice(&121u64.to_le_bytes());
        fs::write(&path, bytes)?;
        let out_of_bounds = verify_elf(&path).is_err();
        bytes[96..104].copy_from_slice(&120u64.to_le_bytes());
        bytes[18..20].copy_from_slice(&62u16.to_le_bytes());
        fs::write(&path, bytes)?;
        let wrong_machine = verify_elf(&path).is_err();
        fs::remove_file(path)?;
        assert!(valid && misaligned && out_of_bounds && wrong_machine);
        Ok(())
    }
}
