use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new},
    lookup::numeric,
};

use super::super::revisions::load_enrichment;
use super::super::{
    generation::{
        DeferredRecord, LinkedRecord, PreviousExamples, RunReport, WindowActivity, window_activity,
    },
    proposal::{Batch, ReviewedBatch},
    reconciliation::Reconciliation,
};
use super::{CorpusError, error::CoverageError, workspace::Workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Range {
    pub first: u32,
    pub count: u32,
}

impl Range {
    pub fn last(self) -> u32 {
        self.first + (self.count - 1)
    }
    pub fn path(self, workspace: &Workspace) -> PathBuf {
        workspace
            .windows()
            .join(format!("{:08}-{:08}", self.first, self.last()))
    }
    fn contains(self, record: u32) -> bool {
        (self.first..=self.last()).contains(&record)
    }
    fn coverage(self, source: CoverageError) -> CompilerError {
        CorpusError::Coverage {
            first: self.first,
            last: self.last(),
            source,
        }
        .into()
    }
    fn register_record(self, ordinals: &mut BTreeSet<u32>, record_id: u32) -> Result<()> {
        if !self.contains(record_id) || !ordinals.insert(record_id) {
            return Err(self.coverage(CoverageError::RecordIdentity { record_id }));
        }
        Ok(())
    }
    fn invalid(self, reason: impl Into<String>) -> CompilerError {
        CorpusError::InvalidWindow {
            first: self.first,
            last: self.last(),
            reason: reason.into(),
        }
        .into()
    }
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Completion {
    version: u32,
    range: Range,
    run_sha256: String,
    batch_sha256: Option<String>,
    proposed_entries: usize,
    deferred: Vec<DeferredRecord>,
    linked: Vec<LinkedRecord>,
}

#[derive(Clone, Copy, Debug)]
enum OwnerStatus {
    Proposed,
    Deferred,
}

pub struct Progress {
    pub pending_enrichment: usize,
    pub previous: PreviousExamples,
    pub files: Vec<ReviewedBatch>,
    completed_digests: Vec<String>,
    spellings: BTreeSet<(String, String)>,
    owners: BTreeMap<u32, OwnerStatus>,
    proposed_source_records: usize,
    linked_records: usize,
    linked_to_deferred: usize,
    pub completed_records: u32,
    pub proposed_entries: usize,
    pub deferred_records: usize,
    pub next: Option<Range>,
    pub partial_checkpoint_files: usize,
    activity: WindowActivity,
}

fn regular_bytes(path: &Path) -> Result<Option<Vec<u8>>> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && !metadata.file_type().is_symlink() => fs::read(path)
            .map(Some)
            .map_err(|error| io_error(path, error)),
        Ok(_) => Err(CompilerError::Input {
            path: path.to_path_buf(),
            reason: "expected a regular file".into(),
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(io_error(path, error)),
    }
}

fn exists_directory(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => Ok(true),
        Ok(_) => Err(CompilerError::Input {
            path: path.to_path_buf(),
            reason: "expected a real window directory".into(),
        }),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(io_error(path, error)),
    }
}

impl Progress {
    pub fn scan(workspace: &Workspace, reconciliation: &Reconciliation) -> Result<Self> {
        let mut progress = Self {
            pending_enrichment: 0,
            previous: PreviousExamples::default(),
            files: Vec::new(),
            completed_digests: Vec::new(),
            spellings: BTreeSet::new(),
            owners: BTreeMap::new(),
            proposed_source_records: 0,
            linked_records: 0,
            linked_to_deferred: 0,
            completed_records: 0,
            proposed_entries: 0,
            deferred_records: 0,
            next: None,
            partial_checkpoint_files: 0,
            activity: WindowActivity::default(),
        };
        for range in workspace.ranges() {
            let directory = range.path(workspace);
            let exists = exists_directory(&directory)?;
            if progress.next.is_some() {
                if exists {
                    return Err(range.invalid("unexpected later window after incomplete prefix"));
                }
                continue;
            }
            if !exists {
                progress.next = Some(range);
                continue;
            }
            let path = directory.join("complete.json");
            if let Some(bytes) = regular_bytes(&path)? {
                let completion: Completion =
                    serde_json::from_slice(&bytes).map_err(|error| json_error(&path, error))?;
                progress.register(
                    workspace,
                    reconciliation,
                    range,
                    completion,
                    sha256_hex(&bytes),
                )?;
            } else {
                progress.next = Some(range);
                progress.activity = window_activity(&directory, range.first..=range.last())?;
                progress.partial_checkpoint_files = progress.activity.processed_records;
            }
        }
        Ok(progress)
    }

    pub fn complete(
        &mut self,
        workspace: &Workspace,
        reconciliation: &Reconciliation,
        range: Range,
        report: RunReport,
    ) -> Result<()> {
        if !report.already_accounted.is_empty() {
            return Err(
                range.invalid("fresh baseline unexpectedly returned an already-accounted record")
            );
        }
        let directory = range.path(workspace);
        let batch_sha256 = report
            .batch
            .as_ref()
            .map(|path| -> Result<String> {
                if path != &directory.join("batch.json") {
                    return Err(range.invalid("unexpected proposal path"));
                }
                let bytes =
                    regular_bytes(path)?.ok_or_else(|| range.invalid("missing generated batch"))?;
                Ok(sha256_hex(&bytes))
            })
            .transpose()?;
        let run = regular_bytes(&directory.join("run.json"))?
            .ok_or_else(|| range.invalid("missing run manifest"))?;
        let completion = Completion {
            version: 2,
            range,
            run_sha256: sha256_hex(&run),
            batch_sha256,
            proposed_entries: report.proposed_entries,
            deferred: report.deferred,
            linked: report.linked,
        };
        let path = directory.join("complete.json");
        let bytes =
            serde_json::to_vec_pretty(&completion).map_err(|error| json_error(&path, error))?;
        self.register(
            workspace,
            reconciliation,
            range,
            completion,
            sha256_hex(&bytes),
        )?;
        publish_new(&path, &bytes)?;
        self.partial_checkpoint_files = 0;
        self.activity = WindowActivity::default();
        self.next = if range.last() < workspace.manifest.record_count {
            let first = range.last() + 1;
            Some(Range {
                first,
                count: workspace
                    .manifest
                    .window_records
                    .min(workspace.manifest.record_count - first + 1),
            })
        } else {
            None
        };
        Ok(())
    }

    fn register(
        &mut self,
        workspace: &Workspace,
        reconciliation: &Reconciliation,
        range: Range,
        completion: Completion,
        digest: String,
    ) -> Result<()> {
        if completion.version != 2
            || completion.range != range
            || self.completed_records + 1 != range.first
        {
            return Err(range.invalid("completion identity or sequence mismatch"));
        }
        let actual = completion
            .proposed_entries
            .saturating_add(completion.deferred.len())
            .saturating_add(completion.linked.len());
        if actual != range.count as usize {
            return Err(range.coverage(CoverageError::OutcomeCount {
                expected: range.count as usize,
                actual,
            }));
        }
        let directory = range.path(workspace);
        let run_path = directory.join("run.json");
        let run = regular_bytes(&run_path)?.ok_or_else(|| range.invalid("missing run manifest"))?;
        if sha256_hex(&run) != completion.run_sha256 {
            return Err(range.invalid("run manifest changed"));
        }
        let mut ordinals = BTreeSet::new();
        for item in &completion.deferred {
            range.register_record(&mut ordinals, item.record_id)?;
            if !item
                .reason
                .matches_group_owner(reconciliation, item.record_id)?
            {
                return Err(range.coverage(CoverageError::InvalidDeferral {
                    record_id: item.record_id,
                }));
            }
            self.owners.insert(item.record_id, OwnerStatus::Deferred);
        }
        let path = directory.join("batch.json");
        match (&completion.batch_sha256, regular_bytes(&path)?) {
            (None, None) if completion.proposed_entries == 0 => {}
            (Some(expected), Some(bytes)) if sha256_hex(&bytes) == *expected => {
                let base: Batch =
                    serde_json::from_slice(&bytes).map_err(|error| json_error(&path, error))?;
                let effective = load_enrichment(&directory, base, expected)?;
                let batch = effective.batch;
                if batch.baseline != workspace.manifest.baseline
                    || batch.entries.len() != completion.proposed_entries
                    || batch.entries.is_empty()
                {
                    return Err(range.invalid("batch baseline or entry count mismatch"));
                }
                for proposal in batch.entries {
                    self.pending_enrichment += usize::from(proposal.pending_enrichment());
                    let sources = Reconciliation::proposal_sources(&proposal.entry);
                    let record_id = sources
                        .first()
                        .copied()
                        .ok_or_else(|| range.coverage(CoverageError::MissingPrimarySource))?;
                    range.register_record(&mut ordinals, record_id)?;
                    reconciliation.validate_provenance(record_id, &proposal.entry)?;
                    self.owners.insert(record_id, OwnerStatus::Proposed);
                    self.proposed_source_records += sources.len();
                    let mut local_spellings = BTreeSet::new();
                    for form in std::iter::once(&proposal.entry)
                        .chain(proposal.entry["forms"].as_array().into_iter().flatten())
                    {
                        let reading = form["pinyin"].as_str().ok_or_else(|| {
                            range.coverage(CoverageError::InvalidSpelling { owner: record_id })
                        })?;
                        for key in ["simplified", "traditional"] {
                            let written = form[key].as_str().ok_or_else(|| {
                                range.coverage(CoverageError::InvalidSpelling { owner: record_id })
                            })?;
                            local_spellings.insert((written.to_owned(), numeric(reading)));
                        }
                    }
                    for (form, reading) in local_spellings {
                        if !self.spellings.insert((form.clone(), reading.clone())) {
                            return Err(
                                range.coverage(CoverageError::DuplicateSpelling { form, reading })
                            );
                        }
                    }
                    for example in proposal.examples() {
                        if !self.previous.sentences.insert(example.chinese.clone()) {
                            return Err(range
                                .coverage(CoverageError::DuplicateExample { owner: record_id }));
                        }
                    }
                }
                self.files.push(effective.file);
            }
            _ => return Err(CorpusError::ChangedBatch { path }.into()),
        }
        for item in &completion.linked {
            range.register_record(&mut ordinals, item.record_id)?;
            reconciliation.validate_link(item.record_id, item.owner)?;
            match self.owners.get(&item.owner) {
                Some(OwnerStatus::Proposed) => {}
                Some(OwnerStatus::Deferred) => {
                    self.linked_to_deferred += 1;
                    self.deferred_records += 1;
                }
                None => {
                    return Err(range.coverage(CoverageError::MissingOwner {
                        record_id: item.record_id,
                        owner: item.owner,
                    }));
                }
            }
            self.linked_records += 1;
        }
        if ordinals.len() != range.count as usize {
            return Err(range.coverage(CoverageError::OutcomeCount {
                expected: range.count as usize,
                actual: ordinals.len(),
            }));
        }
        self.completed_records = range.last();
        self.proposed_entries += completion.proposed_entries;
        self.deferred_records += completion.deferred.len();
        let prefix = format!(
            "{}:{digest}",
            self.previous.prefix_sha256.as_deref().unwrap_or("")
        );
        self.previous.prefix_sha256 = Some(sha256_hex(prefix.as_bytes()));
        self.completed_digests.push(digest);
        Ok(())
    }

    pub fn review_digest(&self, workspace: &Workspace) -> Result<String> {
        let hashes = self
            .files
            .iter()
            .map(|file| &file.sha256)
            .collect::<Vec<_>>();
        let bytes = serde_json::to_vec(&(&workspace.manifest, &self.completed_digests, hashes))
            .map_err(|error| json_error(&workspace.root.join("corpus.json"), error))?;
        Ok(sha256_hex(&bytes))
    }

    pub fn summary(&self, workspace: &Workspace) -> Value {
        json!({
            "workspace":workspace.root,
            "source_snapshot_id":1,
            "source_records":workspace.manifest.record_count,
            "reconciliation_sha256":workspace.manifest.reconciliation_sha256,
            "planned_entities":workspace.reconciliation.group_count(),
            "planned_linked_records":workspace.reconciliation.linked_count(),
            "planned_unresolved_records":workspace.reconciliation.unresolved_count(),
            "planned_abbreviation_records":workspace.reconciliation.abbreviation_count(),
            "planned_unresolved_reasons":workspace.reconciliation.unresolved_breakdown(),
            "reference_targets_by_kind":workspace.reconciliation.reference_breakdown(),
            "completed_window_records":self.completed_records,
            "completed_windows":self.completed_digests.len(),
            "proposed_entries":self.proposed_entries,
            "pending_enrichment_entries":self.pending_enrichment,
            "proposed_source_records":self.proposed_source_records,
            "linked_records":self.linked_records,
            "linked_to_deferred_groups":self.linked_to_deferred,
            "deferred_records":self.deferred_records,
            "next_window":self.next,
            "partial_record_checkpoint_files":self.partial_checkpoint_files,
            "partial_window":self.activity,
            "processed_source_records":self.completed_records as usize + self.activity.processed_records,
            "checkpointed_proposed_entries":self.proposed_entries + self.activity.proposed_entries,
            "checkpointed_pending_enrichment_entries":self.pending_enrichment + self.activity.pending_enrichment_entries,
            "checkpointed_deferred_records":self.deferred_records + self.activity.deferred_records,
            "staging_complete":self.next.is_none(),
            "numbered_jsonl_capacity":crate::editorial::BATCH_SIZE,
            "active_canonical_written":false,
            "review_status":"pending_editorial_review"
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Progress, Range, Reconciliation, Workspace, sha256_hex};
    use serde_json::json;
    use std::{collections::BTreeMap, fs};

    #[test]
    fn linked_record_in_later_window_inherits_deferred_owner_status() {
        use super::super::workspace::Manifest;
        use crate::lookup::{Baseline, cedict};
        use std::rc::Rc;

        let root = std::env::temp_dir().join(format!(
            "zipeek-link-window-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("windows")).unwrap();
        let reconciliation = Rc::new(
            Reconciliation::from_records(&[
                cedict("甲 甲 [jia3] /definition/", 1).unwrap(),
                cedict("乙 乙 [jia3] /variant of 甲[jia3]/", 2).unwrap(),
            ])
            .unwrap(),
        );
        let workspace = Workspace {
            root: root.clone(),
            manifest: Manifest {
                version: 6,
                record_count: 2,
                window_records: 1,
                legacy_canonical_sha256: "fixture".into(),
                baseline: Baseline {
                    canonical_sha256: "fixture".into(),
                    source_sha256: BTreeMap::new(),
                },
                catalogue_sha256: BTreeMap::new(),
                reconciliation_sha256: reconciliation.digest().unwrap(),
            },
            reconciliation,
        };
        for range in workspace.ranges() {
            let path = range.path(&workspace);
            fs::create_dir(&path).unwrap();
            let run = b"fixture manifest";
            fs::write(path.join("run.json"), run).unwrap();
            let deferred = if range.first == 1 {
                json!([{"record_id":1,"reason":{"kind":"model_decision","note":"needs review"}}])
            } else {
                json!([])
            };
            let linked = if range.first == 2 {
                json!([{"record_id":2,"owner":1}])
            } else {
                json!([])
            };
            let completion = json!({"version":2,"range":range,"run_sha256":sha256_hex(run),
                "batch_sha256":null,"proposed_entries":0,"deferred":deferred,"linked":linked});
            fs::write(
                path.join("complete.json"),
                serde_json::to_vec(&completion).unwrap(),
            )
            .unwrap();
        }
        let progress = Progress::scan(&workspace, &workspace.reconciliation).unwrap();
        assert_eq!(progress.completed_records, 2);
        assert_eq!(progress.proposed_entries, 0);
        assert_eq!(progress.linked_records, 1);
        assert_eq!(progress.linked_to_deferred, 1);
        assert_eq!(progress.deferred_records, 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn abbreviation_in_later_window_inherits_typed_scope_deferral() {
        use super::super::workspace::Manifest;
        use crate::lookup::{Baseline, cedict};
        use std::rc::Rc;

        let root = std::env::temp_dir().join(format!(
            "zipeek-abbreviation-window-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir_all(root.join("windows")).unwrap();
        let reconciliation = Rc::new(
            Reconciliation::from_records(&[
                cedict("甲 甲 [jia3] /definition/", 1).unwrap(),
                cedict("乙 乙 [yi3] /abbr. of 甲[jia3]/", 2).unwrap(),
            ])
            .unwrap(),
        );
        let workspace = Workspace {
            root: root.clone(),
            manifest: Manifest {
                version: 6,
                record_count: 2,
                window_records: 1,
                legacy_canonical_sha256: "fixture".into(),
                baseline: Baseline {
                    canonical_sha256: "fixture".into(),
                    source_sha256: BTreeMap::new(),
                },
                catalogue_sha256: BTreeMap::new(),
                reconciliation_sha256: reconciliation.digest().unwrap(),
            },
            reconciliation,
        };
        for range in workspace.ranges() {
            let path = range.path(&workspace);
            fs::create_dir(&path).unwrap();
            let run = b"fixture manifest";
            fs::write(path.join("run.json"), run).unwrap();
            let deferred = if range.first == 1 {
                json!([{"record_id":1,"reason":{"kind":"group_review","issue":{"kind":"abbreviation_scope"}}}])
            } else {
                json!([])
            };
            let linked = if range.first == 2 {
                json!([{"record_id":2,"owner":1}])
            } else {
                json!([])
            };
            let completion = json!({"version":2,"range":range,"run_sha256":sha256_hex(run),
                "batch_sha256":null,"proposed_entries":0,"deferred":deferred,"linked":linked});
            fs::write(
                path.join("complete.json"),
                serde_json::to_vec(&completion).unwrap(),
            )
            .unwrap();
        }
        let progress = Progress::scan(&workspace, &workspace.reconciliation).unwrap();
        assert_eq!(progress.completed_records, 2);
        assert_eq!(progress.proposed_entries, 0);
        assert_eq!(progress.linked_records, 1);
        assert_eq!(progress.linked_to_deferred, 1);
        assert_eq!(progress.deferred_records, 2);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn source_window_is_inclusive_and_independent_of_jsonl_capacity() {
        let range = Range {
            first: 125_451,
            count: 42,
        };
        assert_eq!(range.last(), 125_492);
        assert!(range.contains(125_492));
        assert!(!range.contains(125_493));
        assert_eq!(crate::editorial::BATCH_SIZE, 10_000);
    }
}
