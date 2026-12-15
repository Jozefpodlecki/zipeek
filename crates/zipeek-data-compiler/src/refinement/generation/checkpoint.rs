use serde::de::DeserializeOwned;
use std::io::ErrorKind;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    ops::RangeInclusive,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use zipeek_data_protocol::ModelProvenance;

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::{io_error, publish_new, read_json, replace_binary},
    lookup::Baseline,
};

use super::super::proposal::{Example, Proposal, invalid};
pub use super::super::workflow::Stage;

use super::{examples::ExampleReservations, plan::DeferralReason};

const RUN_VERSION: u32 = 4;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    version: u32,
    baseline: Baseline,
    catalogue_sha256: BTreeMap<String, String>,
    reconciliation_sha256: String,
    first_record: u32,
    record_count: u32,
    model: ModelProvenance,
    endpoint_sha256: String,
}

impl Manifest {
    pub fn new(
        baseline: Baseline,
        catalogue_sha256: BTreeMap<String, String>,
        reconciliation_sha256: String,
        first_record: u32,
        record_count: u32,
        model: ModelProvenance,
        endpoint_sha256: String,
    ) -> Self {
        Self {
            version: RUN_VERSION,
            baseline,
            catalogue_sha256,
            reconciliation_sha256,
            first_record,
            record_count,
            model,
            endpoint_sha256,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Outcome {
    Accounted {
        record_id: u32,
    },
    Deferred {
        record_id: u32,
        reason: DeferralReason,
    },
    Linked {
        record_id: u32,
        owner: u32,
    },
    Proposed {
        record_id: u32,
        proposal: Box<Proposal>,
        tool_calls: usize,
        tools: Vec<String>,
    },
}

impl Outcome {
    pub const fn record_id(&self) -> u32 {
        match self {
            Self::Accounted { record_id }
            | Self::Deferred { record_id, .. }
            | Self::Linked { record_id, .. }
            | Self::Proposed { record_id, .. } => *record_id,
        }
    }
}

pub struct Checkpoints {
    root: PathBuf,
    _lock: File,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct StageRecord<T> {
    version: u32,
    record_id: u32,
    stage: Stage,
    input_sha256: String,
    #[serde(default)]
    value_sha256: Option<String>,
    value: T,
}

pub struct RecordStages<'a> {
    checkpoints: &'a Checkpoints,
    record_id: u32,
}

impl RecordStages<'_> {
    pub fn save_examples_progress(&self, fingerprint: &str, value: &[Example]) -> Result<()> {
        let stage = Stage::ExamplesProgress;
        if let Some(saved) = self.read::<Vec<Example>>(stage, fingerprint)? {
            if !value.starts_with(&saved) {
                return Err(CompilerError::CheckpointCorrupt {
                    path: self.path(stage),
                });
            }
            if value == saved.as_slice() {
                return Ok(());
            }
        }
        self.replace_stage(stage, fingerprint, &value)
    }

    pub(super) fn save_visual_progress<T: Serialize>(
        &self,
        fingerprint: &str,
        value: &T,
    ) -> Result<()> {
        let _ = self.read::<Value>(Stage::VisualProgress, fingerprint)?;
        self.replace_stage(Stage::VisualProgress, fingerprint, value)
    }

    fn replace_stage<T: Serialize>(
        &self,
        stage: Stage,
        fingerprint: &str,
        value: &T,
    ) -> Result<()> {
        let record = StageRecord {
            version: 2,
            record_id: self.record_id,
            stage,
            input_sha256: fingerprint.into(),
            value_sha256: Some(value_digest(value)?),
            value,
        };
        replace_binary(&self.path(stage), &encode_json(&record)?)
    }

    pub(super) fn path(&self, stage: Stage) -> PathBuf {
        self.checkpoints.root.join(format!(
            "record-{:08}-{}.json",
            self.record_id,
            stage.name()
        ))
    }

    pub fn has_enrichment(&self) -> Result<bool> {
        for stage in [Stage::Difficulty, Stage::Examples, Stage::ExamplesProgress] {
            if read_stage_record(&self.path(stage), self.record_id, stage, None)?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    pub fn read<T: DeserializeOwned>(&self, stage: Stage, fingerprint: &str) -> Result<Option<T>> {
        let path = self.path(stage);
        let Some(record) = read_stage_record(&path, self.record_id, stage, Some(fingerprint))?
        else {
            return Ok(None);
        };
        tracing::info!(
            stage = stage.name(),
            record_id = self.record_id,
            "Resuming completed inference stage"
        );
        serde_json::from_value(record.value)
            .map(Some)
            .map_err(|source| CompilerError::CheckpointDecode { path, source })
    }

    pub fn verify_or_write<T: Serialize>(
        &self,
        stage: Stage,
        fingerprint: &str,
        value: &T,
    ) -> Result<()> {
        let expected = serde_json::to_value(value).map_err(CompilerError::Serialization)?;
        if let Some(saved) = self.read::<Value>(stage, fingerprint)? {
            if saved != expected {
                return Err(CompilerError::CheckpointCorrupt {
                    path: self.path(stage),
                });
            }
            return Ok(());
        }
        self.write(stage, fingerprint, value)
    }

    pub fn write<T: Serialize>(&self, stage: Stage, fingerprint: &str, value: &T) -> Result<()> {
        let record = StageRecord {
            version: 2,
            record_id: self.record_id,
            stage,
            input_sha256: fingerprint.into(),
            value,
            value_sha256: Some(value_digest(value)?),
        };
        publish_new(&self.path(stage), &encode_json(&record)?)?;
        tracing::info!(
            stage = stage.name(),
            record_id = self.record_id,
            "Inference stage checkpoint saved"
        );
        Ok(())
    }
}

fn read_stage_record(
    path: &Path,
    record_id: u32,
    stage: Stage,
    fingerprint: Option<&str>,
) -> Result<Option<StageRecord<Value>>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() <= 2 * 1024 * 1024 => {
            let record: StageRecord<Value> = read_json(path)?;
            if !matches!(record.version, 1 | 2)
                || record.record_id != record_id
                || record.stage != stage
                || fingerprint.is_some_and(|expected| expected != record.input_sha256.as_str())
            {
                return Err(CompilerError::CheckpointIncompatible {
                    path: path.to_path_buf(),
                    stage,
                });
            }
            if record.version == 2
                && record.value_sha256.as_deref() != Some(value_digest(&record.value)?.as_str())
            {
                return Err(CompilerError::CheckpointCorrupt {
                    path: path.to_path_buf(),
                });
            }
            Ok(Some(record))
        }
        Ok(_) => Err(CompilerError::CheckpointCorrupt {
            path: path.to_path_buf(),
        }),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path, error)),
    }
}

pub fn reserve_stage_examples(
    directory: &Path,
    record_id: u32,
    reservations: &mut ExampleReservations,
) -> Result<()> {
    for stage in [Stage::Examples, Stage::ExamplesProgress] {
        let path = directory.join(format!("record-{record_id:08}-{}.json", stage.name()));
        if let Some(record) = read_stage_record(&path, record_id, stage, None)? {
            let examples: Vec<Example> =
                serde_json::from_value(record.value).map_err(|source| {
                    CompilerError::CheckpointDecode {
                        path: path.clone(),
                        source,
                    }
                })?;
            if examples.len() > 3 {
                return Err(CompilerError::CheckpointCorrupt { path });
            }
            reservations.reserve(record_id, &examples);
        }
    }
    Ok(())
}

pub fn reserve_incomplete_examples(
    directory: &Path,
    ordinals: RangeInclusive<u32>,
    reservations: &mut ExampleReservations,
) -> Result<()> {
    for record_id in ordinals {
        let path = directory.join(format!("record-{record_id:08}.json"));
        if let Some(Outcome::Proposed { proposal, .. }) = read_outcome(&path, record_id)? {
            reservations.reserve(record_id, proposal.examples());
        }
        reserve_stage_examples(directory, record_id, reservations)?;
    }
    Ok(())
}

fn read_outcome(path: &Path, ordinal: u32) -> Result<Option<Outcome>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.len() <= 2 * 1024 * 1024 => {
            let outcome: Outcome = read_json(path)?;
            if outcome.record_id() != ordinal {
                return Err(CompilerError::CheckpointCorrupt {
                    path: path.to_path_buf(),
                });
            }
            Ok(Some(outcome))
        }
        Ok(_) => Err(CompilerError::CheckpointCorrupt {
            path: path.to_path_buf(),
        }),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path, error)),
    }
}

#[derive(Default, Serialize)]
pub struct WindowActivity {
    pub processed_records: usize,
    pub proposed_entries: usize,
    pub deferred_records: usize,
    pub linked_records: usize,
    pub pending_enrichment_entries: usize,
    pub staged_lexical_candidates: usize,
}

pub fn window_activity(directory: &Path, ordinals: RangeInclusive<u32>) -> Result<WindowActivity> {
    let mut activity = WindowActivity::default();
    for ordinal in ordinals {
        if let Some(outcome) = read_outcome(
            &directory.join(format!("record-{ordinal:08}.json")),
            ordinal,
        )? {
            activity.processed_records += 1;
            match outcome {
                Outcome::Proposed { proposal, .. } => {
                    activity.proposed_entries += 1;
                    activity.pending_enrichment_entries +=
                        usize::from(proposal.pending_enrichment());
                }
                Outcome::Deferred { .. } => activity.deferred_records += 1,
                Outcome::Linked { .. } => activity.linked_records += 1,
                Outcome::Accounted { .. } => {}
            }
        }
        let path = directory.join(format!("record-{ordinal:08}-candidate.json"));
        if read_stage_record(&path, ordinal, Stage::Candidate, None)?.is_some() {
            activity.staged_lexical_candidates += 1;
        }
    }
    Ok(activity)
}

fn value_digest<T: Serialize>(value: &T) -> Result<String> {
    let value = serde_json::to_value(value).map_err(CompilerError::Serialization)?;
    Ok(sha256_hex(
        &serde_json::to_vec(&value).map_err(CompilerError::Serialization)?,
    ))
}

pub fn fingerprint<T: Serialize>(value: &T) -> Result<String> {
    Ok(sha256_hex(&encode_json(value)?))
}

pub fn encode_json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value).map_err(CompilerError::Serialization)?;
    bytes.push(b'\n');
    Ok(bytes)
}

impl Checkpoints {
    pub fn open<T: Serialize + DeserializeOwned + PartialEq>(
        output: &Path,
        data: &Path,
        sources: &Path,
        manifest: &T,
    ) -> Result<Self> {
        let data = data.canonicalize().map_err(|error| io_error(data, error))?;
        let sources = sources
            .canonicalize()
            .map_err(|error| io_error(sources, error))?;
        let parent = output
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        let parent = parent
            .canonicalize()
            .map_err(|error| io_error(parent, error))?;
        if parent.starts_with(&data) || parent.starts_with(&sources) {
            return Err(invalid(
                "refinement checkpoints must be outside active canonical and source directories",
            ));
        }
        match fs::symlink_metadata(output) {
            Ok(metadata) => {
                if !metadata.is_dir() || metadata.file_type().is_symlink() {
                    return Err(invalid("refinement output must be a real directory"));
                }
                let existing = output
                    .canonicalize()
                    .map_err(|error| io_error(output, error))?;
                if existing.starts_with(&data) || existing.starts_with(&sources) {
                    return Err(invalid(
                        "refinement checkpoints must be outside active canonical and source directories",
                    ));
                }
                let previous: T = read_json(&output.join("run.json"))?;
                if &previous != manifest {
                    return Err(invalid(
                        "refinement manifest differs from this request; use a new output directory or restore the original baseline, model and range",
                    ));
                }
            }
            Err(error) if error.kind() == ErrorKind::NotFound => {
                fs::create_dir(output).map_err(|error| io_error(output, error))?;
                publish_new(&output.join("run.json"), &encode_json(manifest)?)?;
            }
            Err(error) => return Err(io_error(output, error)),
        }
        let lock_path = output.join("window.lock");
        if fs::symlink_metadata(&lock_path)
            .is_ok_and(|metadata| !metadata.is_file() || metadata.file_type().is_symlink())
        {
            return Err(CompilerError::CheckpointCorrupt { path: lock_path });
        }
        let lock = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&lock_path)
            .map_err(|source| io_error(&lock_path, source))?;
        lock.try_lock()
            .map_err(|source| CompilerError::WorkspaceLock {
                path: lock_path,
                source,
            })?;
        Ok(Self {
            root: output.to_path_buf(),
            _lock: lock,
        })
    }

    pub fn stages(&self, record_id: u32) -> RecordStages<'_> {
        RecordStages {
            checkpoints: self,
            record_id,
        }
    }

    fn outcome_path(&self, ordinal: u32) -> PathBuf {
        self.root.join(format!("record-{ordinal:08}.json"))
    }

    pub fn read(&self, ordinal: u32) -> Result<Option<Outcome>> {
        read_outcome(&self.outcome_path(ordinal), ordinal)
    }

    pub fn write(&self, outcome: &Outcome) -> Result<()> {
        publish_new(
            &self.outcome_path(outcome.record_id()),
            &encode_json(outcome)?,
        )
    }

    pub fn finish(&self, bytes: &[u8]) -> Result<PathBuf> {
        let path = self.root.join("batch.json");
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() => {
                let previous = fs::read(&path).map_err(|error| io_error(&path, error))?;
                if previous != bytes {
                    return Err(invalid(
                        "existing batch.json differs from completed checkpoints",
                    ));
                }
            }
            Ok(_) => return Err(invalid("invalid existing batch.json")),
            Err(error) if error.kind() == ErrorKind::NotFound => publish_new(&path, bytes)?,
            Err(error) => return Err(io_error(&path, error)),
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use std::env;
    use std::slice;

    use super::{Checkpoints, DeferralReason, Outcome, Stage, fingerprint};
    use crate::error::CompilerError;
    use serde_json::json;
    use std::fs::{self, File};

    #[test]
    fn outcome_serialization_keeps_deferred_records_distinct_from_omissions() {
        let outcome = Outcome::Deferred {
            record_id: 2941,
            reason: DeferralReason::ModelDecision {
                note: "variant review".into(),
            },
        };
        let encoded = serde_json::to_value(&outcome).unwrap();
        assert_eq!(
            encoded,
            json!({"status":"deferred","record_id":2941,"reason":{"kind":"model_decision","note":"variant review"}})
        );
        assert_eq!(
            serde_json::from_value::<Outcome>(encoded)
                .unwrap()
                .record_id(),
            2941
        );
    }

    #[test]
    fn completed_stage_is_immutable_and_bound_to_its_input() {
        let root = env::temp_dir().join(format!(
            "zipeek-stage-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let lock = File::create(root.join("window.lock")).unwrap();
        let checkpoints = Checkpoints {
            root: root.clone(),
            _lock: lock,
        };
        let stages = checkpoints.stages(2976);
        let key = fingerprint(&json!({"source":"fixture"})).unwrap();
        let other = fingerprint(&json!({"source":"changed"})).unwrap();
        assert!(
            stages
                .read::<serde_json::Value>(Stage::Research, &key)
                .unwrap()
                .is_none()
        );
        let result = json!({"source_record":2976});
        stages.write(Stage::Research, &key, &result).unwrap();
        assert_eq!(
            stages
                .read::<serde_json::Value>(Stage::Research, &key)
                .unwrap(),
            Some(result.clone())
        );
        assert!(
            stages
                .read::<serde_json::Value>(Stage::Research, &other)
                .is_err()
        );
        assert!(stages.write(Stage::Research, &key, &result).is_err());
        assert!(
            stages
                .read::<serde_json::Value>(Stage::Lexical, &key)
                .unwrap()
                .is_none()
        );
        drop(checkpoints);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn stage_checksums_detect_valid_json_corruption_and_versions_remain_distinct() {
        let root = env::temp_dir().join(format!(
            "zipeek-stage-integrity-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&root).unwrap();
        let checkpoints = Checkpoints {
            root: root.clone(),
            _lock: File::create(root.join("window.lock")).unwrap(),
        };
        let stages = checkpoints.stages(1);
        let key = fingerprint(&"source").unwrap();
        stages
            .write(Stage::Difficulty, &key, &json!({"score":4}))
            .unwrap();
        let path = stages.path(Stage::Difficulty);
        let original = fs::read(&path).unwrap();
        let mut value: serde_json::Value = serde_json::from_slice(&original).unwrap();
        value["value"]["score"] = json!(9);
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(matches!(
            stages.read::<serde_json::Value>(Stage::Difficulty, &key),
            Err(CompilerError::CheckpointCorrupt { .. })
        ));
        value = serde_json::from_slice(&original).unwrap();
        value["version"] = json!(99);
        fs::write(&path, serde_json::to_vec(&value).unwrap()).unwrap();
        assert!(matches!(
            stages.read::<serde_json::Value>(Stage::Difficulty, &key),
            Err(CompilerError::CheckpointIncompatible { .. })
        ));
        let example = |chinese: &str| super::Example {
            sense_index: 0,
            chinese: chinese.into(),
            traditional: chinese.into(),
            pinyin: "yi1".into(),
            english: "fixture".into(),
            provider: "fixture".into(),
            model: "fixture".into(),
        };
        let one = example("一");
        let two = example("二");
        stages
            .save_examples_progress(&key, slice::from_ref(&one))
            .unwrap();
        stages
            .save_examples_progress(&key, &[one.clone(), two.clone()])
            .unwrap();
        assert_eq!(
            stages
                .read::<Vec<super::Example>>(Stage::ExamplesProgress, &key)
                .unwrap(),
            Some(vec![one.clone(), two])
        );
        assert!(matches!(
            stages.save_examples_progress(&key, &[one]),
            Err(CompilerError::CheckpointCorrupt { .. })
        ));
        drop(checkpoints);
        fs::remove_dir_all(root).unwrap();
    }
}
