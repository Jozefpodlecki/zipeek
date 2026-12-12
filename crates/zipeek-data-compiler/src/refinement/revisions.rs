use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new},
};

use super::{
    CorpusError,
    proposal::{Batch, BatchKind, ReviewedBatch},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnrichmentRevision {
    version: u32,
    base_sha256: String,
    previous_sha256: String,
    pub batch: Batch,
}

pub struct EffectiveBatch {
    pub batch: Batch,
    pub file: ReviewedBatch,
    count: usize,
    base_sha256: String,
}

pub fn load_enrichment(directory: &Path, base: Batch, base_digest: &str) -> Result<EffectiveBatch> {
    let mut effective = EffectiveBatch {
        batch: base,
        file: ReviewedBatch {
            path: directory.join("batch.json"),
            sha256: base_digest.into(),
            kind: BatchKind::Base,
        },
        count: 0,
        base_sha256: base_digest.into(),
    };
    let mut paths = Vec::new();
    for item in fs::read_dir(directory).map_err(|source| io_error(directory, source))? {
        let item = item.map_err(|source| io_error(directory, source))?;
        if item
            .file_name()
            .to_str()
            .is_some_and(|name| name.starts_with("enrichment-") && name.ends_with(".json"))
        {
            paths.push(item.path());
        }
    }
    paths.sort();
    for (offset, path) in paths.into_iter().enumerate() {
        let expected = directory.join(format!("enrichment-{:08}.json", offset + 1));
        let metadata = fs::symlink_metadata(&path).map_err(|source| io_error(&path, source))?;
        if path != expected
            || !metadata.is_file()
            || metadata.file_type().is_symlink()
            || metadata.len() > 32 * 1024 * 1024
        {
            return Err(CorpusError::ChangedBatch { path }.into());
        }
        let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
        let revision: EnrichmentRevision =
            serde_json::from_slice(&bytes).map_err(|source| json_error(&path, source))?;
        if revision.version != 1
            || revision.base_sha256 != base_digest
            || revision.previous_sha256 != effective.file.sha256
            || !valid_transition(&effective.batch, &revision.batch)?
        {
            return Err(CorpusError::ChangedBatch { path }.into());
        }
        effective.batch = revision.batch;
        effective.file = ReviewedBatch {
            path,
            sha256: sha256_hex(&bytes),
            kind: BatchKind::Enrichment,
        };
        effective.count += 1;
    }
    Ok(effective)
}

pub fn publish_enrichment(directory: &Path, before: EffectiveBatch, after: Batch) -> Result<bool> {
    if !valid_transition(&before.batch, &after)? {
        return Err(CorpusError::ChangedBatch {
            path: before.file.path,
        }
        .into());
    }
    if serde_json::to_value(&before.batch).map_err(CompilerError::Serialization)?
        == serde_json::to_value(&after).map_err(CompilerError::Serialization)?
    {
        return Ok(false);
    }
    let path = directory.join(format!("enrichment-{:08}.json", before.count + 1));
    let revision = EnrichmentRevision {
        version: 1,
        base_sha256: before.base_sha256,
        previous_sha256: before.file.sha256,
        batch: after,
    };
    let bytes = serde_json::to_vec_pretty(&revision).map_err(CompilerError::Serialization)?;
    publish_new(&path, &bytes)?;
    Ok(true)
}

fn valid_transition(before: &Batch, after: &Batch) -> Result<bool> {
    if before.baseline != after.baseline || before.entries.len() != after.entries.len() {
        return Ok(false);
    }
    for (before, after) in before.entries.iter().zip(&after.entries) {
        if before.entry != after.entry || before.editorial_note != after.editorial_note {
            return Ok(false);
        }
        if !before.difficulty.is_pending()
            && serde_json::to_value(&before.difficulty).map_err(CompilerError::Serialization)?
                != serde_json::to_value(&after.difficulty).map_err(CompilerError::Serialization)?
        {
            return Ok(false);
        }
        if !before.examples.is_pending()
            && serde_json::to_value(&before.examples).map_err(CompilerError::Serialization)?
                != serde_json::to_value(&after.examples).map_err(CompilerError::Serialization)?
        {
            return Ok(false);
        }
        for retained in before.examples() {
            if !after.examples().iter().any(|example| example == retained) {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::{load_enrichment, publish_enrichment, valid_transition};
    use crate::{
        digest::sha256_hex,
        lookup::Baseline,
        refinement::{
            proposal::{Batch, Example, Proposal, decode_batch},
            workflow::{Enrichment, PendingReason},
        },
    };
    use serde_json::json;
    use std::{
        collections::BTreeMap,
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn batch() -> Batch {
        Batch {
            baseline: Baseline {
                canonical_sha256: "fixture".into(),
                source_sha256: BTreeMap::new(),
            },
            entries: vec![Proposal {
                entry: json!({"simplified":"犯怵","traditional":"犯怵","pinyin":"fan4 chu4"}),
                editorial_note: "fixture".into(),
                difficulty: Enrichment::Pending {
                    reason: PendingReason::NotRequested,
                    attempts: 0,
                },
                examples: Enrichment::Pending {
                    reason: PendingReason::ModelRepairExhausted,
                    attempts: 2,
                },
            }],
        }
    }

    fn example() -> Example {
        Example {
            sense_index: 0,
            chinese: "他有些犯怵。".into(),
            traditional: "他有些犯怵。".into(),
            pinyin: "ta1 you3 xie1 fan4 chu4".into(),
            english: "He feels a little nervous.".into(),
            provider: "fixture".into(),
            model: "fixture".into(),
        }
    }

    #[test]
    fn partial_enrichment_changes_reviewed_bytes_without_changing_the_base() {
        let root = env::temp_dir().join(format!(
            "zipeek-revisions-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let original = batch();
        let bytes = serde_json::to_vec(&original).unwrap();
        fs::write(root.join("batch.json"), &bytes).unwrap();
        let digest = sha256_hex(&bytes);
        let before = load_enrichment(&root, original.clone(), &digest).unwrap();
        let mut after = original.clone();
        after.entries[0].examples = Enrichment::Partial {
            value: vec![example()],
            reason: PendingReason::ModelRepairExhausted,
            attempts: 2,
        };
        assert!(publish_enrichment(&root, before, after).unwrap());
        let recovered = load_enrichment(&root, original.clone(), &digest).unwrap();
        assert_ne!(recovered.file.sha256, digest);
        assert!(recovered.batch.entries[0].pending_enrichment());
        assert_eq!(recovered.batch.entries[0].examples(), &[example()]);
        let decoded = decode_batch(
            &fs::read(&recovered.file.path).unwrap(),
            recovered.file.kind,
        )
        .unwrap();
        assert_eq!(decoded.entries[0].examples(), &[example()]);
        assert_eq!(fs::read(root.join("batch.json")).unwrap(), bytes);
        let mut completed = recovered.batch.clone();
        completed.entries[0].examples = Enrichment::Complete {
            value: vec![example()],
        };
        assert!(publish_enrichment(&root, recovered, completed.clone()).unwrap());
        let recovered = load_enrichment(&root, original.clone(), &digest).unwrap();
        assert!(!publish_enrichment(&root, recovered, completed).unwrap());
        assert!(load_enrichment(&root, original, "changed-base").is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn enrichment_cannot_change_lexical_contents_or_discard_completed_work() {
        let mut before = batch();
        before.entries[0].examples = Enrichment::Complete {
            value: vec![example()],
        };
        let mut changed = before.clone();
        changed.entries[0].entry["simplified"] = json!("别的词");
        assert!(!valid_transition(&before, &changed).unwrap());
        changed = before.clone();
        changed.entries[0].examples = Enrichment::Pending {
            reason: PendingReason::Deadline,
            attempts: 1,
        };
        assert!(!valid_transition(&before, &changed).unwrap());
        before.entries[0].examples = Enrichment::Partial {
            value: vec![example()],
            reason: PendingReason::Deadline,
            attempts: 1,
        };
        changed = before.clone();
        changed.entries[0].examples = Enrichment::Complete { value: Vec::new() };
        assert!(!valid_transition(&before, &changed).unwrap());
    }
}
