use std::{collections::BTreeMap, fs, path::Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{
    digest::encode_hex,
    error::{CompilerError, Result},
    jsonl::{io_error, numbered_batches},
};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Baseline {
    pub canonical_sha256: String,
    pub source_sha256: BTreeMap<u32, String>,
}

pub fn canonical_digest(directory: &Path) -> Result<String> {
    let mut paths = numbered_batches(directory)?;
    paths.push(directory.join("metadata.json"));
    for name in [
        "omissions.jsonl",
        "example_sentences.jsonl",
        "entry_example_sentences.jsonl",
        "difficulty/assessments.jsonl",
    ] {
        let path = directory.join(name);
        if path.try_exists().map_err(|error| io_error(&path, error))? {
            paths.push(path);
        }
    }
    let methodology = directory.join("difficulty");
    if methodology.is_dir() {
        for name in [
            "framework.json",
            "scale.json",
            "hanzi.json",
            "vocabulary.json",
            "grammar.json",
            "calibration.json",
        ] {
            paths.push(methodology.join(name));
        }
    }
    if directory.join("visual").is_dir() {
        for name in ["methodology.json", "families.jsonl", "representations.jsonl", "assessments.jsonl"] {
            paths.push(directory.join("visual").join(name));
        }
    }
    paths.sort();
    let mut digest = Sha256::new();
    for path in paths {
        let name = path
            .strip_prefix(directory)
            .map_err(|_| CompilerError::Usage("invalid baseline path".into()))?
            .to_string_lossy()
            .replace('\\', "/");
        let bytes = fs::read(&path).map_err(|error| io_error(&path, error))?;
        digest.update((name.len() as u64).to_le_bytes());
        digest.update(name.as_bytes());
        digest.update((bytes.len() as u64).to_le_bytes());
        digest.update(bytes);
    }
    Ok(encode_hex(&digest.finalize()[..]))
}
