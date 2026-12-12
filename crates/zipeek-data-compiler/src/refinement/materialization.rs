use std::iter;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use thiserror::Error;
use zipeek_data_protocol::LexicalEntry;

use crate::{
    digest::sha256_hex,
    editorial::BATCH_SIZE,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new, read_json},
    lookup::{Baseline, SourceIndex, entry_sources, numeric},
};

use super::proposal::{Proposal, materialize_entry};

#[derive(Debug, Error)]
pub enum MaterializationError {
    #[error(
        "candidate journal is incompatible with the source, identity or reconciliation baseline: {path:?}"
    )]
    Incompatible { path: PathBuf },
    #[error("candidate journal integrity failed at sequence {sequence}: {path:?}")]
    Corrupt { path: PathBuf, sequence: usize },
    #[error("candidate owner {owner} has changed lexical contents")]
    ChangedEntity { owner: u32 },
    #[error("candidate source record {record_id} already belongs to another entity")]
    DuplicateSource { record_id: u32 },
    #[error("candidate spelling {form} {reading} already belongs to another entity")]
    DuplicateSpelling { form: String, reading: String },
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    baseline: Baseline,
    reconciliation_sha256: String,
    entry_id_high_water: u32,
    sense_id_high_water: u32,
    partition_capacity: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Commit {
    version: u32,
    sequence: usize,
    owner: u32,
    previous_sha256: String,
    lexical_sha256: String,
    lexical: Value,
    entry: LexicalEntry,
    line_sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Seal {
    version: u32,
    partition: usize,
    entries: usize,
    bytes: u64,
    sha256: String,
}

pub struct CandidateStore {
    root: PathBuf,
    owners: BTreeMap<u32, String>,
    sources: BTreeSet<u32>,
    spellings: BTreeSet<(String, String)>,
    entry_id: u32,
    sense_id: u32,
    previous_sha256: String,
    _lock: File,
}

fn line(entry: &LexicalEntry, path: &Path) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec(entry).map_err(|source| json_error(path, source))?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn ensure_directory(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(MaterializationError::Incompatible { path: path.into() }.into()),
        Err(source) if source.kind() == ErrorKind::NotFound => {
            fs::create_dir(path).map_err(|source| io_error(path, source))
        }
        Err(source) => Err(io_error(path, source)),
    }
}

impl CandidateStore {
    pub fn status(root: &Path) -> Result<Value> {
        let directory = root.join("commits");
        if !directory
            .try_exists()
            .map_err(|source| io_error(&directory, source))?
        {
            return Ok(
                json!({"journalled_candidates":0,"sealed_partitions":0,"capacity":BATCH_SIZE}),
            );
        }
        let mut counts = Vec::new();
        for (directory, suffix) in [(directory, ".json"), (root.join("seals"), ".json")] {
            let mut count = 0usize;
            for item in fs::read_dir(&directory).map_err(|source| io_error(&directory, source))? {
                let item = item.map_err(|source| io_error(&directory, source))?;
                if item.file_name().to_str().is_some_and(|name| {
                    name.strip_suffix(suffix)
                        .is_some_and(|stem| stem.bytes().all(|byte| byte.is_ascii_digit()))
                }) {
                    count += 1;
                }
            }
            counts.push(count);
        }
        Ok(
            json!({"journalled_candidates":counts.first(),"sealed_partitions":counts.get(1),"capacity":BATCH_SIZE,"integrity_checked":false}),
        )
    }

    pub fn contains(&self, owner: u32) -> bool {
        self.owners.contains_key(&owner)
    }

    pub fn open(root: &Path, index: &SourceIndex, reconciliation_sha256: &str) -> Result<Self> {
        ensure_directory(root)?;
        let lock_path = root.join("publication.lock");
        if fs::symlink_metadata(&lock_path)
            .is_ok_and(|metadata| !metadata.is_file() || metadata.file_type().is_symlink())
        {
            return Err(MaterializationError::Incompatible { path: lock_path }.into());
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
        for name in ["commits", "entries", "seals"] {
            ensure_directory(&root.join(name))?;
        }
        let path = root.join("manifest.json");
        let manifest = Manifest {
            version: 1,
            baseline: index.baseline.clone(),
            reconciliation_sha256: reconciliation_sha256.into(),
            entry_id_high_water: index.dictionary.entry_id_high_water,
            sense_id_high_water: index.dictionary.sense_id_high_water,
            partition_capacity: BATCH_SIZE,
        };
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => {
                if read_json::<Manifest>(&path)? != manifest {
                    return Err(MaterializationError::Incompatible { path }.into());
                }
            }
            Ok(_) => return Err(MaterializationError::Incompatible { path }.into()),
            Err(source) if source.kind() == ErrorKind::NotFound => {
                publish_new(
                    &path,
                    &serde_json::to_vec(&manifest).map_err(|source| json_error(&path, source))?,
                )?;
            }
            Err(source) => return Err(io_error(&path, source)),
        }
        let mut store = Self {
            root: root.into(),
            owners: BTreeMap::new(),
            sources: BTreeSet::new(),
            spellings: BTreeSet::new(),
            entry_id: manifest.entry_id_high_water,
            sense_id: manifest.sense_id_high_water,
            previous_sha256: sha256_hex(
                &serde_json::to_vec(&manifest).map_err(|source| json_error(&path, source))?,
            ),
            _lock: lock,
        };
        store.recover()?;
        Ok(store)
    }

    pub(super) fn publish(&mut self, owner: u32, proposal: &Proposal) -> Result<()> {
        let lexical_sha256 =
            sha256_hex(&serde_json::to_vec(&proposal.entry).map_err(CompilerError::Serialization)?);
        if let Some(previous) = self.owners.get(&owner) {
            return if *previous == lexical_sha256 {
                Ok(())
            } else {
                Err(MaterializationError::ChangedEntity { owner }.into())
            };
        }
        let mut entry_id = self.entry_id;
        let mut sense_id = self.sense_id;
        let entry = materialize_entry(proposal.entry.clone(), &mut entry_id, &mut sense_id)?;
        self.check_unique(owner, &entry)?;
        let sequence = self.owners.len() + 1;
        let path = self.commit_path(sequence);
        let commit = Commit {
            version: 1,
            sequence,
            owner,
            previous_sha256: self.previous_sha256.clone(),
            lexical_sha256,
            lexical: proposal.entry.clone(),
            line_sha256: sha256_hex(&line(&entry, &path)?),
            entry,
        };
        let bytes = serde_json::to_vec(&commit).map_err(|source| json_error(&path, source))?;
        publish_new(&path, &bytes)?;
        self.append(&commit)?;
        self.register(commit, sha256_hex(&bytes));
        tracing::info!(
            published_candidates = self.owners.len(),
            sealed_partitions = self.owners.len() / BATCH_SIZE,
            entity_id = self.entry_id,
            owner,
            "Candidate publication committed"
        );
        Ok(())
    }

    fn commit_path(&self, sequence: usize) -> PathBuf {
        self.root
            .join("commits")
            .join(format!("{sequence:08}.json"))
    }

    fn partition_path(&self, sequence: usize) -> PathBuf {
        self.root
            .join("entries")
            .join(format!("{:03}.jsonl", partition(sequence)))
    }

    fn check_unique(&self, owner: u32, entry: &LexicalEntry) -> Result<()> {
        if self
            .owners
            .last_key_value()
            .is_some_and(|(&previous, _)| owner <= previous)
        {
            return Err(MaterializationError::ChangedEntity { owner }.into());
        }
        for record_id in entry_sources(entry)
            .filter(|source| source.snapshot_id.get() == 1)
            .map(|source| source.record_id.get())
        {
            if self.sources.contains(&record_id) {
                return Err(MaterializationError::DuplicateSource { record_id }.into());
            }
        }
        for form in iter::once((&entry.simplified, &entry.traditional, &entry.pinyin)).chain(
            entry
                .forms
                .iter()
                .map(|form| (&form.simplified, &form.traditional, &form.pinyin)),
        ) {
            for written in [form.0, form.1] {
                if self.spellings.contains(&(written.clone(), numeric(form.2))) {
                    return Err(MaterializationError::DuplicateSpelling {
                        form: written.clone(),
                        reading: numeric(form.2),
                    }
                    .into());
                }
            }
        }
        Ok(())
    }

    fn register(&mut self, commit: Commit, digest: String) {
        self.entry_id = commit.entry.id.get();
        self.sense_id = commit
            .entry
            .senses
            .last()
            .map_or(self.sense_id, |sense| sense.id.get());
        for source in entry_sources(&commit.entry) {
            if source.snapshot_id.get() == 1 {
                self.sources.insert(source.record_id.get());
            }
        }
        for (a, b, reading) in iter::once((
            &commit.entry.simplified,
            &commit.entry.traditional,
            &commit.entry.pinyin,
        ))
        .chain(
            commit
                .entry
                .forms
                .iter()
                .map(|form| (&form.simplified, &form.traditional, &form.pinyin)),
        ) {
            for written in [a, b] {
                self.spellings.insert((written.clone(), numeric(reading)));
            }
        }
        self.owners.insert(commit.owner, commit.lexical_sha256);
        self.previous_sha256 = digest;
    }

    fn append(&self, commit: &Commit) -> Result<()> {
        let path = self.partition_path(commit.sequence);
        regular_or_absent(&path)?;
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)
            .map_err(|source| io_error(&path, source))?;
        file.write_all(&line(&commit.entry, &path)?)
            .and_then(|()| file.sync_all())
            .map_err(|source| io_error(&path, source))?;
        drop(file);
        if commit.sequence % BATCH_SIZE == 0 {
            self.seal(partition(commit.sequence), &path)?;
        }
        Ok(())
    }

    fn seal(&self, partition: usize, path: &Path) -> Result<()> {
        let bytes = fs::read(path).map_err(|source| io_error(path, source))?;
        let seal = Seal {
            version: 1,
            partition,
            entries: BATCH_SIZE,
            bytes: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
        };
        let destination = self.root.join("seals").join(format!("{partition:03}.json"));
        regular_or_absent(&destination)?;
        let encoded =
            serde_json::to_vec(&seal).map_err(|source| json_error(&destination, source))?;
        if destination
            .try_exists()
            .map_err(|source| io_error(&destination, source))?
        {
            if fs::read(&destination).map_err(|source| io_error(&destination, source))? != encoded {
                return Err(MaterializationError::Corrupt {
                    path: destination,
                    sequence: partition * BATCH_SIZE,
                }
                .into());
            }
        } else {
            publish_new(&destination, &encoded)?;
        }
        Ok(())
    }

    fn recover(&mut self) -> Result<()> {
        let directory = self.root.join("commits");
        let mut paths = Vec::new();
        for item in fs::read_dir(&directory).map_err(|source| io_error(&directory, source))? {
            let item = item.map_err(|source| io_error(&directory, source))?;
            if item
                .file_name()
                .to_string_lossy()
                .starts_with(".zipeek-refine-")
            {
                continue;
            }
            paths.push(item.path());
        }
        paths.sort();
        let total = paths.len();
        let seals = self.root.join("seals");
        for item in fs::read_dir(&seals).map_err(|source| io_error(&seals, source))? {
            let item = item.map_err(|source| io_error(&seals, source))?;
            let name = item.file_name();
            if name
                .to_str()
                .is_some_and(|name| name.starts_with(".zipeek-refine-"))
            {
                continue;
            }
            let number = name
                .to_str()
                .and_then(|name| name.strip_suffix(".json"))
                .and_then(|stem| stem.parse::<usize>().ok());
            if number.is_none_or(|number| {
                number == 0
                    || number > total / BATCH_SIZE
                    || name.to_str() != Some(format!("{number:03}.json").as_str())
            }) {
                return Err(MaterializationError::Corrupt {
                    path: item.path(),
                    sequence: total,
                }
                .into());
            }
            regular_or_absent(&item.path())?;
        }
        let entries = self.root.join("entries");
        for item in fs::read_dir(&entries).map_err(|source| io_error(&entries, source))? {
            let item = item.map_err(|source| io_error(&entries, source))?;
            let name = item.file_name();
            let number = name
                .to_str()
                .and_then(|name| name.strip_suffix(".jsonl"))
                .and_then(|stem| stem.parse::<usize>().ok());
            if number.is_none_or(|number| {
                number == 0
                    || number > total.div_ceil(BATCH_SIZE)
                    || name.to_str() != Some(format!("{number:03}.jsonl").as_str())
            }) {
                return Err(MaterializationError::Corrupt {
                    path: item.path(),
                    sequence: total,
                }
                .into());
            }
            regular_or_absent(&item.path())?;
        }
        let mut active: Option<(PathBuf, File, u64)> = None;
        for (offset, path) in paths.into_iter().enumerate() {
            let sequence = offset + 1;
            regular_or_absent(&path)?;
            if fs::metadata(&path)
                .map_err(|source| io_error(&path, source))?
                .len()
                > 2 * 1024 * 1024
            {
                return Err(MaterializationError::Corrupt { path, sequence }.into());
            }
            let commit: Commit = read_json(&path)?;
            if path != self.commit_path(sequence)
                || commit.sequence != sequence
                || commit.version != 1
                || commit.previous_sha256 != self.previous_sha256
                || commit.entry.id.get() != self.entry_id.checked_add(1).unwrap_or(0)
            {
                return Err(MaterializationError::Corrupt { path, sequence }.into());
            }
            let mut entry_id = self.entry_id;
            let mut sense_id = self.sense_id;
            let materialized =
                materialize_entry(commit.lexical.clone(), &mut entry_id, &mut sense_id)?;
            if materialized != commit.entry
                || sha256_hex(
                    &serde_json::to_vec(&commit.lexical).map_err(CompilerError::Serialization)?,
                ) != commit.lexical_sha256
            {
                return Err(MaterializationError::Corrupt { path, sequence }.into());
            }
            self.check_unique(commit.owner, &commit.entry)?;
            let expected = line(&commit.entry, &path)?;
            if sha256_hex(&expected) != commit.line_sha256 {
                return Err(MaterializationError::Corrupt { path, sequence }.into());
            }
            let partition_path = self.partition_path(sequence);
            regular_or_absent(&partition_path)?;
            if active
                .as_ref()
                .is_none_or(|(previous, _, _)| *previous != partition_path)
            {
                let file = OpenOptions::new()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(false)
                    .open(&partition_path)
                    .map_err(|source| io_error(&partition_path, source))?;
                active = Some((partition_path.clone(), file, 0));
            }
            let Some((_, file, position)) = active.as_mut() else {
                return Err(MaterializationError::Corrupt { path, sequence }.into());
            };
            let length = file
                .metadata()
                .map_err(|source| io_error(&partition_path, source))?
                .len();
            let mut actual = vec![0; expected.len()];
            file.seek(SeekFrom::Start(*position))
                .map_err(|source| io_error(&partition_path, source))?;
            if length < *position + expected.len() as u64 {
                if sequence != total {
                    return Err(MaterializationError::Corrupt {
                        path: partition_path,
                        sequence,
                    }
                    .into());
                }
                file.set_len(*position)
                    .and_then(|()| file.seek(SeekFrom::Start(*position)).map(|_| ()))
                    .and_then(|()| file.write_all(&expected))
                    .and_then(|()| file.sync_all())
                    .map_err(|source| io_error(&partition_path, source))?;
            } else {
                file.read_exact(&mut actual)
                    .map_err(|source| io_error(&partition_path, source))?;
                if actual != expected {
                    return Err(MaterializationError::Corrupt {
                        path: partition_path,
                        sequence,
                    }
                    .into());
                }
            }
            *position += expected.len() as u64;
            if sequence % BATCH_SIZE == 0 || sequence == total {
                if file
                    .metadata()
                    .map_err(|source| io_error(&partition_path, source))?
                    .len()
                    != *position
                {
                    return Err(MaterializationError::Corrupt {
                        path: partition_path,
                        sequence,
                    }
                    .into());
                }
            }
            let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
            self.register(commit, sha256_hex(&bytes));
            if sequence % BATCH_SIZE == 0 {
                self.seal(partition(sequence), &partition_path)?;
            }
        }
        tracing::info!(recovered_candidates = self.owners.len(), sealed_partitions = self.owners.len() / BATCH_SIZE,
            workspace = %self.root.display(), "Candidate journal recovered");
        Ok(())
    }
}

fn partition(sequence: usize) -> usize {
    (sequence - 1) / BATCH_SIZE + 1
}

fn regular_or_absent(path: &Path) -> Result<()> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => Ok(()),
        Ok(_) => Err(MaterializationError::Incompatible { path: path.into() }.into()),
        Err(source) if source.kind() == ErrorKind::NotFound => Ok(()),
        Err(source) => Err(io_error(path, source)),
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use std::path::PathBuf;

    use super::{CandidateStore, MaterializationError, Seal, partition};
    use crate::refinement::{
        proposal::Proposal,
        workflow::{Enrichment, PendingReason},
    };
    use crate::{digest::sha256_hex, error::CompilerError};
    use serde_json::json;
    use std::{
        collections::{BTreeMap, BTreeSet},
        fs::{self, File, OpenOptions},
        io::Write,
        path::Path,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn fixture(path: &Path) -> CandidateStore {
        fs::create_dir_all(path.join("commits")).unwrap();
        fs::create_dir_all(path.join("entries")).unwrap();
        fs::create_dir_all(path.join("seals")).unwrap();
        CandidateStore {
            root: path.into(),
            owners: BTreeMap::new(),
            sources: BTreeSet::new(),
            spellings: BTreeSet::new(),
            entry_id: 0,
            sense_id: 0,
            previous_sha256: "fixture".into(),
            _lock: File::create(path.join("publication.lock")).unwrap(),
        }
    }

    fn temporary(name: &str) -> PathBuf {
        env::temp_dir().join(format!(
            "zipeek-candidates-{name}-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ))
    }

    fn proposal(owner: u32) -> Proposal {
        Proposal {
            entry: json!({"simplified":format!("词{owner}"),"traditional":format!("詞{owner}"),"pinyin":"ci2", "kind":"word",
            "senses":[{"glosses":["fixture"]}],"sources":[{"snapshot_id":1,"record_id":owner}]}),
            difficulty: Enrichment::Pending {
                reason: PendingReason::NotRequested,
                attempts: 0,
            },
            examples: Enrichment::Pending {
                reason: PendingReason::NotRequested,
                attempts: 0,
            },
            editorial_note: "fixture".into(),
        }
    }

    #[test]
    fn unique_entries_roll_over_at_ten_thousand() {
        for (count, expected) in [
            (1, 1),
            (9_999, 1),
            (10_000, 1),
            (10_001, 2),
            (20_000, 2),
            (20_001, 3),
        ] {
            assert_eq!(partition(count), expected);
        }
    }

    #[test]
    fn publication_is_idempotent_and_recovers_an_interrupted_final_append() {
        let root = temporary("resume");
        let mut store = fixture(&root);
        assert!(!root.join("entries/001.jsonl").exists());
        store.publish(1, &proposal(1)).unwrap();
        let first = fs::read(root.join("entries/001.jsonl")).unwrap();
        store.publish(1, &proposal(1)).unwrap();
        assert_eq!(fs::read(root.join("entries/001.jsonl")).unwrap(), first);
        store.publish(2, &proposal(2)).unwrap();
        let path = root.join("entries/001.jsonl");
        let complete = fs::read(&path).unwrap();
        File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_len(first.len() as u64 + 7)
            .unwrap();
        drop(store);
        let mut recovered = fixture(&root);
        recovered.recover().unwrap();
        assert_eq!(fs::read(&path).unwrap(), complete);
        recovered.publish(2, &proposal(2)).unwrap();
        assert_eq!(recovered.owners.len(), 2);
        let mut changed = proposal(2);
        changed.entry["simplified"] = json!("改变");
        assert!(matches!(
            recovered.publish(2, &changed),
            Err(CompilerError::Materialization(
                MaterializationError::ChangedEntity { owner: 2 }
            ))
        ));
        drop(recovered);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn committed_corruption_and_unjournalled_rows_are_rejected() {
        let root = temporary("corruption");
        let mut store = fixture(&root);
        store.publish(1, &proposal(1)).unwrap();
        let path = root.join("entries/001.jsonl");
        OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap()
            .write_all(b"{}\n")
            .unwrap();
        drop(store);
        let mut recovered = fixture(&root);
        assert!(matches!(
            recovered.recover(),
            Err(CompilerError::Materialization(
                MaterializationError::Corrupt { .. }
            ))
        ));
        drop(recovered);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn full_partition_is_sealed_and_subsequent_append_uses_the_next_file() {
        let root = temporary("partition");
        let mut store = fixture(&root);
        let path = root.join("entries/001.jsonl");
        let mut bytes = Vec::new();
        for owner in 1..10_000 {
            store.owners.insert(owner, "fixture".into());
            bytes.extend_from_slice(b"{\"fixture\":true}\n");
        }
        fs::write(&path, &bytes).unwrap();
        store.entry_id = 9_999;
        store.sense_id = 9_999;
        store.publish(10_000, &proposal(10_000)).unwrap();
        let sealed = fs::read(&path).unwrap();
        assert_eq!(
            sealed
                .split(|byte| *byte == b'\n')
                .filter(|line| !line.is_empty())
                .count(),
            10_000
        );
        let seal: Seal =
            serde_json::from_slice(&fs::read(root.join("seals/001.json")).unwrap()).unwrap();
        assert_eq!(seal.entries, 10_000);
        assert_eq!(seal.sha256, sha256_hex(&sealed));
        store.publish(10_001, &proposal(10_001)).unwrap();
        assert_eq!(fs::read(&path).unwrap(), sealed);
        assert_eq!(
            fs::read_to_string(root.join("entries/002.jsonl"))
                .unwrap()
                .lines()
                .count(),
            1
        );
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }
}
