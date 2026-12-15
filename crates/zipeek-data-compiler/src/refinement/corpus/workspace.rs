use crate::refinement::proposal;
use std::io::ErrorKind;
use std::mem;
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    path::{Path, PathBuf},
    rc::Rc,
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use zipeek_data_protocol::{Dictionary, validate_dictionary};

use crate::{
    digest::sha256_hex,
    editorial,
    error::{CompilerError, Result},
    jsonl::{io_error, json_error, publish_new, read_json},
    lookup::{Baseline, SourceIndex, canonical_digest},
};

use super::super::{generation::MAX_BATCH_RECORDS, reconciliation::Reconciliation};
use super::{CorpusError, windows::Range};

const VERSION: u32 = 6;
const REQUIRED_RESET_FILES: &[&str] =
    &["corpus.json", "reconciliation.json", "baseline", "windows"];
const FRESH_INSTALL_ORDER: &[&str] = &["baseline", "windows", "reconciliation.json", "corpus.json"];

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
    CorpusError::Workspace {
        path: path.to_path_buf(),
        reason: reason.into(),
    }
    .into()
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
    let sources = sources
        .canonicalize()
        .map_err(|error| io_error(sources, error))?;
    if overlaps(path, &data) || overlaps(path, &sources) {
        return Err(CorpusError::ProtectedOutput {
            path: path.to_path_buf(),
        }
        .into());
    }
    Ok(())
}

fn new_path(path: &Path) -> Result<PathBuf> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));
    let parent = parent
        .canonicalize()
        .map_err(|error| io_error(parent, error))?;
    let name = path
        .file_name()
        .ok_or_else(|| invalid(path, "missing directory name"))?;
    Ok(parent.join(name))
}

fn lock_root(root: &Path) -> Result<File> {
    let path = root.join("workspace.lock");
    match fs::symlink_metadata(&path) {
        Ok(metadata) if !metadata.is_file() || metadata.file_type().is_symlink() => {
            return Err(invalid(&path, "lock must be a regular file"));
        }
        Ok(_) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(&path, error)),
    }
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|error| io_error(&path, error))?;
    file.try_lock()
        .map_err(|source| CompilerError::WorkspaceLock { path, source })?;
    Ok(file)
}

fn reset_regular_file(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path).map_err(|error| io_error(path, error))?;
    if !metadata.is_file()
        || metadata.file_type().is_symlink()
        || path
            .canonicalize()
            .map_err(|error| io_error(path, error))?
            .as_path()
            != path
    {
        return Err(invalid(
            path,
            "reset requires a regular workspace file, not a link",
        ));
    }
    Ok(())
}

fn validate_reset_tree(path: &Path) -> Result<()> {
    if real_directory(path)?.as_path() != path {
        return Err(invalid(
            path,
            "reset refuses a directory that resolves outside its expected path",
        ));
    }
    for item in fs::read_dir(path).map_err(|error| io_error(path, error))? {
        let item = item.map_err(|error| io_error(path, error))?;
        let child = item.path();
        let metadata = fs::symlink_metadata(&child).map_err(|error| io_error(&child, error))?;
        if metadata.file_type().is_symlink() {
            return Err(invalid(&child, "reset refuses linked workspace contents"));
        }
        if metadata.is_dir() {
            validate_reset_tree(&child)?;
        } else {
            reset_regular_file(&child)?;
        }
    }
    Ok(())
}

fn reset_inventory(root: &Path) -> Result<Vec<&'static str>> {
    let manifest_path = root.join("corpus.json");
    reset_regular_file(&manifest_path)?;
    let manifest: Manifest = read_json(&manifest_path)?;
    if !(2..=VERSION).contains(&manifest.version)
        || manifest.record_count == 0
        || manifest.window_records == 0
    {
        return Err(invalid(
            root,
            "reset requires a recognised refinement corpus manifest",
        ));
    }
    for item in fs::read_dir(root).map_err(|error| io_error(root, error))? {
        let item = item.map_err(|error| io_error(root, error))?;
        let name = item.file_name();
        let Some(name) = name.to_str() else {
            return Err(invalid(
                &item.path(),
                "reset refuses an unrecognised workspace entry",
            ));
        };
        if !REQUIRED_RESET_FILES.contains(&name) && !matches!(name, "candidates" | "workspace.lock")
        {
            return Err(invalid(
                &item.path(),
                "reset refuses unrelated or accepted output; move it out of the workspace first",
            ));
        }
    }
    for name in ["corpus.json", "reconciliation.json"] {
        reset_regular_file(&root.join(name))?;
    }
    for name in ["baseline", "windows"] {
        validate_reset_tree(&root.join(name))?;
    }
    let mut entries = REQUIRED_RESET_FILES.to_vec();
    let candidates = root.join("candidates");
    match fs::symlink_metadata(&candidates) {
        Ok(_) => {
            validate_reset_tree(&candidates)?;
            entries.push("candidates");
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(&candidates, error)),
    }
    Ok(entries)
}

fn move_reset_entry(from: &Path, to: &Path, name: &str) -> Result<()> {
    let source = from.join(name);
    let destination = to.join(name);
    match fs::symlink_metadata(&destination) {
        Ok(_) => {
            return Err(invalid(
                &destination,
                "reset will not overwrite an existing path",
            ));
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(&destination, error)),
    }
    fs::rename(&source, &destination).map_err(|error| io_error(&source, error))
}

fn replace_reset_contents(
    root: &Path,
    fresh: &Path,
    previous: &Path,
    entries: &[&str],
) -> Result<()> {
    let mut displaced = Vec::new();
    let mut installed = Vec::new();
    let result = (|| -> Result<()> {
        for &name in entries {
            move_reset_entry(root, previous, name)?;
            displaced.push(name);
        }
        for &name in FRESH_INSTALL_ORDER {
            move_reset_entry(fresh, root, name)?;
            installed.push(name);
        }
        Ok(())
    })();
    if let Err(error) = result {
        for name in installed.into_iter().rev() {
            if let Err(restore) = move_reset_entry(root, fresh, name) {
                tracing::error!(error = %restore, "Could not restore staged reset entry");
            }
        }
        for name in displaced.into_iter().rev() {
            if let Err(restore) = move_reset_entry(previous, root, name) {
                tracing::error!(error = %restore, "Could not restore previous refinement entry");
            }
        }
        tracing::error!(previous = %previous.display(), fresh = %fresh.display(),
            "Refinement reset failed; remaining previous and staged data retained");
        return Err(error);
    }
    Ok(())
}

fn fresh_seed(mut dictionary: Dictionary) -> Result<Dictionary> {
    for entry in mem::take(&mut dictionary.entries) {
        dictionary.retired_entry_ids.push(entry.id);
        dictionary
            .retired_sense_ids
            .extend(entry.senses.into_iter().map(|sense| sense.id));
    }
    dictionary.retired_sentence_ids.extend(
        mem::take(&mut dictionary.example_sentences)
            .into_iter()
            .map(|sentence| sentence.id),
    );
    dictionary.entry_example_sentences.clear();
    dictionary.omissions.clear();
    let difficulty = dictionary
        .difficulty
        .as_mut()
        .ok_or_else(|| proposal::invalid("canonical difficulty methodology is required"))?;
    difficulty.assessments.clear();
    if let Some(visual) = &mut dictionary.visual {
        visual.assessments.clear();
    }
    dictionary.canonicalize();
    validate_dictionary(&dictionary)?;
    Ok(dictionary)
}

impl Workspace {
    pub fn init(path: &Path, data: &Path, sources: &Path) -> Result<Self> {
        match fs::symlink_metadata(path) {
            Ok(_) => return Self::open(path, data, sources),
            Err(error) if error.kind() == ErrorKind::NotFound => {}
            Err(error) => return Err(io_error(path, error)),
        }
        let root = new_path(path)?;
        protected(&root, data, sources)?;
        tracing::info!(workspace = %root.display(), "Initializing independent fresh dictionary baseline");
        let legacy = SourceIndex::load(data, sources)?;
        let record_count = legacy
            .dictionary
            .source_snapshots
            .iter()
            .find(|snapshot| snapshot.id.get() == 1)
            .ok_or(CompilerError::SourceInventory)?
            .record_count;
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
            let bytes =
                serde_json::to_vec_pretty(&manifest).map_err(|error| json_error(&path, error))?;
            publish_new(&path, &bytes)?;
            Ok(())
        })();
        if let Err(error) = result {
            let _ = fs::remove_dir_all(&root);
            return Err(error);
        }
        Self::open(&root, data, sources)
    }

    pub fn reset(path: &Path, data: &Path, sources: &Path) -> Result<Self> {
        match fs::symlink_metadata(path) {
            Ok(_) => {}
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Self::init(path, data, sources);
            }
            Err(error) => return Err(io_error(path, error)),
        }
        let root = real_directory(path)?;
        if root != new_path(path)? {
            return Err(invalid(path, "reset refuses linked workspace paths"));
        }
        protected(&root, data, sources)?;
        reset_regular_file(&root.join("corpus.json"))?;
        let _lock = lock_root(&root)?;
        let entries = reset_inventory(&root)?;
        let parent = root
            .parent()
            .ok_or_else(|| invalid(&root, "reset requires a workspace parent directory"))?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| invalid(&root, format!("invalid reset clock: {error}")))?
            .as_nanos();
        let staging = parent.join(format!(
            ".zipeek-refinement-reset-{}-{timestamp}",
            std::process::id()
        ));
        fs::create_dir(&staging).map_err(|error| io_error(&staging, error))?;
        let fresh = staging.join("fresh");
        let previous = staging.join("previous");
        let prepare = (|| -> Result<()> {
            Self::init(&fresh, data, sources)?;
            fs::create_dir(&previous).map_err(|error| io_error(&previous, error))?;
            Ok(())
        })();
        if let Err(error) = prepare {
            if let Err(cleanup) = fs::remove_dir_all(&staging) {
                tracing::warn!(path = %staging.display(), error = %cleanup, "Could not remove unused reset staging directory");
            }
            return Err(error);
        }
        tracing::info!(workspace = %root.display(), "Replacing detached refinement workspace with a fresh baseline");
        replace_reset_contents(&root, &fresh, &previous, &entries)?;
        let workspace = match Self::open(&root, data, sources) {
            Ok(workspace) => workspace,
            Err(error) => {
                tracing::error!(previous = %previous.display(), "Fresh workspace could not be opened; previous data retained");
                return Err(error);
            }
        };
        fs::remove_dir_all(&staging).map_err(|error| io_error(&staging, error))?;
        tracing::info!(workspace = %root.display(), "Detached refinement workspace reset completed");
        Ok(workspace)
    }

    pub fn open(path: &Path, data: &Path, sources: &Path) -> Result<Self> {
        let root = real_directory(path)?;
        protected(&root, data, sources)?;
        let manifest_path = root.join("corpus.json");
        let manifest: Manifest = read_json(&manifest_path)?;
        if manifest.version != VERSION
            || manifest.record_count == 0
            || manifest.window_records != MAX_BATCH_RECORDS
        {
            return Err(invalid(
                &root,
                "unsupported corpus manifest or window policy; select a new workspace or deliberately reset the configured refinement workspace",
            ));
        }
        for directory in ["baseline", "windows"] {
            let expected = root.join(directory);
            if real_directory(&expected)? != expected {
                return Err(invalid(
                    &expected,
                    "workspace child resolves outside its expected path",
                ));
            }
        }
        let plan_path = root.join("reconciliation.json");
        let metadata =
            fs::symlink_metadata(&plan_path).map_err(|error| io_error(&plan_path, error))?;
        if !metadata.is_file() || metadata.file_type().is_symlink() {
            return Err(CorpusError::ReconciliationChanged { path: plan_path }.into());
        }
        let bytes = fs::read(&plan_path).map_err(|error| io_error(&plan_path, error))?;
        if sha256_hex(&bytes) != manifest.reconciliation_sha256 {
            return Err(CorpusError::ReconciliationChanged { path: plan_path }.into());
        }
        let reconciliation: Reconciliation =
            serde_json::from_slice(&bytes).map_err(|error| json_error(&plan_path, error))?;
        reconciliation.validate_structure(manifest.record_count)?;
        let workspace = Self {
            root,
            manifest,
            reconciliation: Rc::new(reconciliation),
        };
        workspace.ensure_active(data)?;
        if canonical_digest(&workspace.baseline())? != workspace.manifest.baseline.canonical_sha256
        {
            return Err(CorpusError::SeedBaselineChanged {
                path: workspace.root.clone(),
            }
            .into());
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
        (1..=self.manifest.record_count)
            .step_by(self.manifest.window_records as usize)
            .map(|first| Range {
                first,
                count: self
                    .manifest
                    .window_records
                    .min(self.manifest.record_count - first + 1),
            })
    }

    pub fn ensure_active(&self, data: &Path) -> Result<()> {
        if canonical_digest(data)? != self.manifest.legacy_canonical_sha256 {
            return Err(CorpusError::ActiveBaselineChanged {
                path: self.root.clone(),
            }
            .into());
        }
        Ok(())
    }

    pub fn load_index(&self, sources: &Path) -> Result<SourceIndex> {
        let index = SourceIndex::load(&self.baseline(), sources)?;
        if index.baseline != self.manifest.baseline
            || index.catalogue_sha256 != self.manifest.catalogue_sha256
            || !index.dictionary.entries.is_empty()
            || !index.accounted_cedict().is_empty()
            || index
                .dictionary
                .source_snapshots
                .iter()
                .find(|s| s.id.get() == 1)
                .map(|s| s.record_count)
                != Some(self.manifest.record_count)
        {
            return Err(CorpusError::SeedBaselineChanged {
                path: self.root.clone(),
            }
            .into());
        }
        Ok(index)
    }

    pub fn lock(&self) -> Result<File> {
        let file = lock_root(&self.root)?;
        let current: Manifest = read_json(&self.root.join("corpus.json"))?;
        if current != self.manifest {
            return Err(invalid(
                &self.root,
                "workspace changed before the writer lock was acquired; reopen it",
            ));
        }
        Ok(file)
    }

    pub fn candidate_output(&self, path: &Path, data: &Path, sources: &Path) -> Result<PathBuf> {
        let path = new_path(path)?;
        protected(&path, data, sources)?;
        if overlaps(&path, &self.baseline())
            || overlaps(&path, &self.windows())
            || [
                "reconciliation.json",
                "corpus.json",
                "workspace.lock",
                "candidates",
            ]
            .iter()
            .any(|name| overlaps(&path, &self.root.join(name)))
            || self.root.starts_with(&path)
        {
            return Err(CorpusError::ProtectedOutput { path }.into());
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::{
        Manifest, VERSION, Workspace, fresh_seed, lock_root, replace_reset_contents,
        reset_inventory,
    };
    use crate::{editorial, error::CompilerError, lookup::Baseline};
    use std::{
        collections::BTreeMap,
        fs,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    fn test_root(name: &str) -> PathBuf {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = env::temp_dir().join(format!(
            "zipeek-reset-{name}-{}-{timestamp}",
            std::process::id()
        ));
        fs::create_dir(&path).unwrap();
        path.canonicalize().unwrap()
    }

    fn reset_fixture(root: &Path, version: u32) {
        let manifest = Manifest {
            version,
            record_count: 125492,
            window_records: 50,
            legacy_canonical_sha256: "a".repeat(64),
            baseline: Baseline {
                canonical_sha256: "b".repeat(64),
                source_sha256: BTreeMap::new(),
            },
            catalogue_sha256: BTreeMap::new(),
            reconciliation_sha256: "c".repeat(64),
        };
        fs::write(
            root.join("corpus.json"),
            serde_json::to_vec(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(root.join("reconciliation.json"), b"fixture").unwrap();
        fs::create_dir(root.join("baseline")).unwrap();
        fs::create_dir(root.join("windows")).unwrap();
    }

    #[test]
    fn reset_inventory_accepts_old_manifest_but_protects_unrelated_output() {
        let root = test_root("inventory");
        assert!(reset_inventory(&root).is_err());
        reset_fixture(&root, 4);
        assert_eq!(
            reset_inventory(&root).unwrap(),
            vec!["corpus.json", "reconciliation.json", "baseline", "windows"]
        );
        fs::create_dir(root.join("canonical")).unwrap();
        assert!(reset_inventory(&root).is_err());
        fs::remove_dir(root.join("canonical")).unwrap();
        fs::write(root.join("unrelated.txt"), b"keep").unwrap();
        assert!(reset_inventory(&root).is_err());
        assert_eq!(
            fs::read(root.join("unrelated.txt")).unwrap().as_slice(),
            b"keep"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reset_refuses_workspace_with_active_writer() {
        let parent = test_root("locked");
        let root = parent.join("workspace");
        let data = parent.join("data");
        let sources = parent.join("sources");
        for path in [&root, &data, &sources] {
            fs::create_dir(path).unwrap();
        }
        reset_fixture(&root, 4);
        let writer = lock_root(&root).unwrap();
        assert!(matches!(
            Workspace::reset(&root, &data, &sources),
            Err(CompilerError::WorkspaceLock { .. })
        ));
        assert!(root.join("corpus.json").is_file());
        assert!(root.join("windows").is_dir());
        drop(writer);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn reset_swaps_generated_contents_without_replacing_the_writer_lock() {
        let parent = test_root("swap");
        let root = parent.join("workspace");
        let fresh = parent.join("fresh");
        let previous = parent.join("previous");
        for path in [&root, &fresh, &previous] {
            fs::create_dir(path).unwrap();
        }
        reset_fixture(&root, 4);
        reset_fixture(&fresh, VERSION);
        fs::create_dir(root.join("candidates")).unwrap();
        fs::write(root.join("candidates/old.json"), b"old").unwrap();
        let writer = lock_root(&root).unwrap();
        let entries = reset_inventory(&root).unwrap();
        replace_reset_contents(&root, &fresh, &previous, &entries).unwrap();
        assert!(root.join("workspace.lock").is_file());
        assert!(!root.join("candidates").exists());
        assert_eq!(
            fs::read(previous.join("candidates/old.json"))
                .unwrap()
                .as_slice(),
            b"old"
        );
        let manifest: Manifest =
            serde_json::from_slice(&fs::read(root.join("corpus.json")).unwrap()).unwrap();
        assert_eq!(manifest.version, VERSION);
        drop(writer);
        fs::remove_dir_all(parent).unwrap();
    }

    #[test]
    fn reset_swap_restores_previous_entries_on_install_failure() {
        let parent = test_root("rollback");
        let root = parent.join("workspace");
        let fresh = parent.join("fresh");
        let previous = parent.join("previous");
        for path in [&root, &fresh, &previous] {
            fs::create_dir(path).unwrap();
        }
        reset_fixture(&root, 4);
        reset_fixture(&fresh, VERSION);
        fs::write(root.join("windows/checkpoint.json"), b"original").unwrap();
        fs::remove_file(fresh.join("reconciliation.json")).unwrap();
        let writer = lock_root(&root).unwrap();
        let entries = reset_inventory(&root).unwrap();
        assert!(replace_reset_contents(&root, &fresh, &previous, &entries).is_err());
        assert_eq!(
            fs::read(root.join("windows/checkpoint.json"))
                .unwrap()
                .as_slice(),
            b"original"
        );
        let manifest: Manifest =
            serde_json::from_slice(&fs::read(root.join("corpus.json")).unwrap()).unwrap();
        assert_eq!(manifest.version, 4);
        assert!(root.join("workspace.lock").is_file());
        drop(writer);
        fs::remove_dir_all(parent).unwrap();
    }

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
        assert_eq!(
            seed.retired_entry_ids.len(),
            seed.entry_id_high_water as usize
        );
        assert_eq!(
            seed.retired_sense_ids.len(),
            seed.sense_id_high_water as usize
        );
        assert_eq!(
            seed.retired_sentence_ids.len(),
            seed.sentence_id_high_water as usize
        );
        assert_eq!(seed.source_snapshots, original.source_snapshots);
        assert_eq!(seed.categories, original.categories);
        assert!(seed.difficulty.unwrap().assessments.is_empty());
    }
}
