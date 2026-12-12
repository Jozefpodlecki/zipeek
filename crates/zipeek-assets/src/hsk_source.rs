use fs::OpenOptions;
use io::Error as IoError;
use io::ErrorKind;
use io::Result as IoResult;
use std::result::Result as StdResult;
use std::{
    error::Error,
    fs,
    io::{self, Write},
    path::Path,
    process,
};

use super::{git_objects::GitObjectCache, sha256_hex};

type Result<T> = StdResult<T, Box<dyn Error + Send + Sync>>;
const REPOSITORY: &str = "https://github.com/jelleverheyen/hsk-vocabulary.git";
const REVISION: &str = "a66fd30b9580da2c2af7eb19e4b9d8099a29c061";
const FILES: &[(&str, &str, usize, &str)] = &[
    (
        "complete.json",
        "hsk-complete-a66fd30.json",
        9668204,
        "fc474be223d2196b13bfc7c13e10054f1793c2f840eb1287dfc9620fa0d507d2",
    ),
    (
        "LICENSE",
        "HSK-LICENSE.txt",
        1075,
        "bc66c3799c6e6bc4c7671e6224baf00fad0ea735fe7aed429279de0a17d0d1d8",
    ),
    (
        "README.md",
        "HSK-SOURCE-README.txt",
        9522,
        "8fd758eaaacc89a96ff1fbdc2a059b5d57d0160919a1b3a9dd722a9822d29169",
    ),
];

pub fn prepare(data: &Path, cache_dir: &Path) -> Result<()> {
    fs::create_dir_all(data)?;
    let mut missing = Vec::new();
    for &(upstream, local, size, hash) in FILES {
        let path = data.join(local);
        match fs::symlink_metadata(&path) {
            Ok(metadata) => {
                if !metadata.is_file()
                    || metadata.len() != size as u64
                    || sha256_hex(&fs::read(&path)?) != hash
                {
                    return Err(format!("Invalid pinned HSK input: {}", path.display()).into());
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                missing.push((upstream, local, size, hash));
            }
            Err(error) => return Err(error.into()),
        }
    }
    if missing.is_empty() {
        println!("HSK inputs already verified");
        return Ok(());
    }
    fs::create_dir_all(cache_dir)?;
    let cache = GitObjectCache::new(&cache_dir.join("source.json"));
    cache.initialize(REPOSITORY, REVISION)?;
    let paths: Vec<_> = missing.iter().map(|entry| entry.0).collect();
    let objects = cache.inventory(REVISION, &paths)?;
    let ids = paths
        .iter()
        .map(|path| {
            objects
                .get(*path)
                .cloned()
                .ok_or_else(|| IoError::other(format!("Missing pinned HSK blob {path}")))
        })
        .collect::<IoResult<Vec<_>>>()?;
    cache.acquire(&ids)?;
    let mut reader = cache.reader()?;
    let mut verified = Vec::new();
    for ((_, local, size, hash), id) in missing.into_iter().zip(ids) {
        let bytes = reader.read_bounded_blob(&id, Some(size), 16 * 1024 * 1024)?;
        if sha256_hex(&bytes) != hash {
            return Err(format!("Pinned HSK checksum mismatch: {local}").into());
        }
        verified.push((local, bytes));
    }
    reader.finish()?;

    for (local, bytes) in verified {
        let stage = data.join(format!(
            ".dictionary-download-hsk-{}-{local}",
            process::id()
        ));
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&stage)?;
        let result = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        let result = result.and_then(|_| fs::hard_link(&stage, data.join(local)));
        let cleanup = fs::remove_file(&stage);
        result?;
        cleanup?;
        println!("Prepared pinned HSK input {local}");
    }
    Ok(())
}
