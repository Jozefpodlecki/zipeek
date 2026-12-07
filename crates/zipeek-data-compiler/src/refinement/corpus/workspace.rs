use std::{collections::BTreeMap, fs::{self, File, OpenOptions}, path::{Path, PathBuf}, rc::Rc};

use serde::{Deserialize, Serialize};
use zipeek_data_protocol::{Dictionary, validate_dictionary};

use crate::{
    digest::sha256_hex,
    editorial,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new, read_json},
    lookup::{Baseline, SourceIndex, canonical_digest},
};

use super::{CorpusError, Range};
use super::super::{generation::MAX_BATCH_RECORDS, reconciliation::Reconciliation};

const VERSION: u32 = 2;

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub version: u32,
    pub record_count: u32,
    pub window_records: u32,
    pub legacy_canonical_sha256: String,
    pub baseline: Baseline,
    pub catalogue_sha256: BTreeMap<String, String>,
    pub reconciliation_sha256: String,
}

pub struct Workspace {
    pub root: PathBuf,
    pub manifest: Manifest,
    pub reconciliation: Rc<Reconciliation>,
}

fn invalid(path: &Path, reason: impl Into<String>) -> CompilerError {
    CorpusError::Workspace { path: path.to_path_buf(), reason: reason.into() }.into()
}

fn real_directory(path: &Path) -> Result<PathBuf> {
    let metadata = fs::symlink_metadata(path).map_err(|error| io_error(path, error))?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(invalid(path, "expected a real directory, not a link"));
    }
    path.canonicalize().map_err(|error| io_error(path, error))
}

fn overlaps(a: &Path, b: &Path) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

fn protected(path: &Path, data: &Path, sources: &Path) -> Result<()> {
    let data = data.canonicalize().map_err(|error| io_error(data, error))?;
    let sources = sources.canonicalize().map_err(|error| io_error(sources, error))?;
    if overlaps(path, &data) || overlaps(path, &sources) {
        return Err(CorpusError::ProtectedOutput { path: path.to_path_buf() }.into());
    }
    Ok(())
}

fn new_path(path: &Path) -> Result<PathBuf> {
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|error| io_error(parent, error))?;
    let name = path.file_name().ok_or_else(|| invalid(path, "missing directory name"))?;
    Ok(parent.join(name))
}

fn fresh_seed(mut dictionary: Dictionary) -> Result<Dictionary> {
    for entry in std::mem::take(&mut dictionary.entries) {
        dictionary.retired_entry_ids.push(entry.id);
        dictionary.retired_sense_ids.extend(entry.senses.into_iter().map(|sense| sense.id));
    }
    dictionary.retired_sentence_ids.extend(std::mem::take(&mut dictionary.example_sentences).into_iter().map(|sentence| sentence.id));
    dictionary.entry_example_sentences.clear();
    dictionary.omissions.clear();
    let difficulty = dictionary.difficulty.as_mut()
        .ok_or_else(|| crate::refinement::proposal::invalid("canonical difficulty methodology is required"))?;
    difficulty.assessments.clear();
    dictionary.canonicalize();
    validate_dictionary(&dictionary)?;
    Ok(dictionary)
}

impl Workspace {
    pub fn init(path: &Path, data: &Path, sources: &Path) -> Result<Self> {
        match fs::symlink_metadata(path) {
            Ok(_) => return Self::open(path, data, sources),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(path, error)),
        }
        let root = new_path(path)?;
        protected(&root, data, sources)?;
        tracing::info!(workspace = %root.display(), "Initializing independent fresh dictionary baseline");
        let legacy = SourceIndex::load(data, sources)?;
        let record_count = legacy.dictionary.source_snapshots.iter().find(|snapshot| snapshot.id.get() == 1)
            .ok_or(CompilerError::SourceInventory)?.record_count;
        let reconciliation = Reconciliation::build(&legacy)?;
        let reconciliation_path = root.join("reconciliation.json");
        let reconciliation_bytes = serde_json::to_vec(&reconciliation)
            .map_err(|error| json_error(&reconciliation_path, error))?;
        let reconciliation_sha256 = sha256_hex(&reconciliation_bytes);
        let seed = fresh_seed(legacy.dictionary.clone())?;
        fs::create_dir(&root).map_err(|error| io_error(&root, error))?;
        let result = (|| -> Result<()> {
            let baseline_directory = root.join("baseline");
            editorial::export(seed, &baseline_directory)?;
            let windows = root.join("windows");
            fs::create_dir(&windows).map_err(|error| io_error(&windows, error))?;
            legacy.ensure_current(data, sources)?;
            let mut baseline = legacy.baseline.clone();
            baseline.canonical_sha256 = canonical_digest(&baseline_directory)?;
            publish_new(&reconciliation_path, &reconciliation_bytes)?;
            let manifest = Manifest {
                version: VERSION,
                record_count,
                window_records: MAX_BATCH_RECORDS,
                legacy_canonical_sha256: legacy.baseline.canonical_sha256.clone(),
                baseline,
                catalogue_sha256: legacy.catalogue_sha256.clone(),
                reconciliation_sha256,
            };
            let path = root.join("corpus.json");
            let bytes = serde_json::to_vec_pretty(&manifest).map_err(|error| json_error(&path, error))?;
            publish_new(&path, &bytes)?;
            Ok(())
        })();
        if let Err(error) = result {
            let _ = fs::remove_dir_all(&root);
            return Err(error);
        }
        Self::open(&root, data, sources)
    }

    pub fn open(path: &Path, data: &Path, sources: &Path) -> Result<Self> {
        let root = real_directory(path)?;
        protected(&root, data, sources)?;
        let manifest_path = root.join("corpus.json");
        let manifest: Manifest = read_json(&manifest_path)?;
        if manifest.version != VERSION || manifest.record_count == 0 || manifest.window_records != MAX_BATCH_RECORDS {
            return Err(invalid(&root, "unsupported corpus manifest or window policy"));
        }
        for directory in ["baseline", "windows"] {
            let expected = root.join(directory);
            if real_directory(&expected)? != expected {
                return Err(invalid(&expected, "workspace child resolves outside its expected path"));
            }
        }
        let plan_path = root.join("reconciliation.json");
        let metadata = fs::symlink_metadata(&plan_path).map_err(|error| io_error(&plan_path, error))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(CorpusError::ReconciliationChanged { path: plan_path }.into());
        }
        let bytes = fs::read(&plan_path).map_err(|error| io_error(&plan_path, error))?;
        if sha256_hex(&bytes) != manifest.reconciliation_sha256 {
            return Err(CorpusError::ReconciliationChanged { path: plan_path }.into());
        }
        let reconciliation: Reconciliation = serde_json::from_slice(&bytes)
            .map_err(|error| json_error(&plan_path, error))?;
        reconciliation.validate_structure(manifest.record_count)?;
        let workspace = Self { root, manifest, reconciliation: Rc::new(reconciliation) };
        workspace.ensure_active(data)?;
        if canonical_digest(&workspace.baseline())? != workspace.manifest.baseline.canonical_sha256 {
            return Err(CorpusError::SeedBaselineChanged { path: workspace.root.clone() }.into());
        }
        Ok(workspace)
    }

    pub fn baseline(&self) -> PathBuf {
        self.root.join("baseline")
    }

    pub fn windows(&self) -> PathBuf {
        self.root.join("windows")
    }

    pub fn ranges(&self) -> impl Iterator<Item = Range> + '_ {
        (1..=self.manifest.record_count).step_by(self.manifest.window_records as usize).map(|first| Range {
            first,
            count: self.manifest.window_records.min(self.manifest.record_count - first + 1),
        })
    }

    pub fn ensure_active(&self, data: &Path) -> Result<()> {
        if canonical_digest(data)? != self.manifest.legacy_canonical_sha256 {
            return Err(CorpusError::ActiveBaselineChanged { path: self.root.clone() }.into());
        }
        Ok(())
    }

    pub fn load_index(&self, sources: &Path) -> Result<SourceIndex> {
        let index = SourceIndex::load(&self.baseline(), sources)?;
        if index.baseline != self.manifest.baseline || index.catalogue_sha256 != self.manifest.catalogue_sha256
            || !index.dictionary.entries.is_empty() || !index.accounted_cedict().is_empty()
            || index.dictionary.source_snapshots.iter().find(|s| s.id.get() == 1).map(|s| s.record_count) != Some(self.manifest.record_count)
        {
            return Err(CorpusError::SeedBaselineChanged { path: self.root.clone() }.into());
        }
        Ok(index)
    }

    pub fn lock(&self) -> Result<File> {
        let path = self.root.join("workspace.lock");
        match fs::symlink_metadata(&path) {
            Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => return Err(invalid(&path, "lock must be a regular file")),
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(&path, error)),
        }
        let file = OpenOptions::new().read(true).write(true).create(true).truncate(false).open(&path)
            .map_err(|error| io_error(&path, error))?;
        file.try_lock().map_err(|source| CompilerError::WorkspaceLock { path, source })?;
        Ok(file)
    }

    pub fn candidate_output(&self, path: &Path, data: &Path, sources: &Path) -> Result<PathBuf> {
        let path = new_path(path)?;
        protected(&path, data, sources)?;
        if overlaps(&path, &self.baseline()) || overlaps(&path, &self.windows())
            || ["reconciliation.json", "corpus.json", "workspace.lock", "candidates"].iter().any(|name| overlaps(&path, &self.root.join(name)))
            || self.root.starts_with(&path) {
            return Err(CorpusError::ProtectedOutput { path }.into());
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use crate::editorial;
    use super::fresh_seed;

    #[test]
    fn fresh_baseline_reserves_every_existing_identity_but_no_lexical_record() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
        let original = editorial::load(&root, None).unwrap();
        let seed = fresh_seed(original.clone()).unwrap();
        assert!(seed.entries.is_empty());
        assert!(seed.omissions.is_empty());
        assert!(seed.example_sentences.is_empty());
        assert!(seed.entry_example_sentences.is_empty());
        assert_eq!(seed.entry_id_high_water, original.entry_id_high_water);
        assert_eq!(seed.sense_id_high_water, original.sense_id_high_water);
        assert_eq!(seed.sentence_id_high_water, original.sentence_id_high_water);
        assert_eq!(seed.retired_entry_ids.len(), seed.entry_id_high_water as usize);
        assert_eq!(seed.retired_sense_ids.len(), seed.sense_id_high_water as usize);
        assert_eq!(seed.retired_sentence_ids.len(), seed.sentence_id_high_water as usize);
        assert_eq!(seed.source_snapshots, original.source_snapshots);
        assert_eq!(seed.categories, original.categories);
        assert!(seed.difficulty.unwrap().assessments.is_empty());
    }
}
