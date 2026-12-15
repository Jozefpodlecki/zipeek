use zipeek_core::cedict::normalize_pronunciation;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
    rc::Rc,
};

use serde::{Deserialize, Serialize};
use tokio::runtime::Builder;
use zipeek_ai_protocol::prompts::visual_representation as prompt;
use zipeek_data_protocol::{Dictionary, LexicalEntry, ModelProvenance, SenseId};
use zipeek_data_protocol::visual::*;

use super::{MAX_BATCH_RECORDS, ModelConfig, checkpoint::{Checkpoints, RecordStages, fingerprint}, inference::Inference};
use super::super::workflow::{Enrichment, PendingReason, Stage};
use crate::{
    digest::sha256_hex,
    editorial,
    error::{CompilerError, Result},
    jsonl::{io_error, read_json},
    lookup::{Baseline, SourceIndex},
    visual,
};

const CONTRACT: &str = "visual-enrichment-v3";

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VisualManifest {
    contract: String,
    baseline: Baseline,
    catalogue_sha256: BTreeMap<String, String>,
    methodology_sha256: String,
    first_sense: u32,
    count: u32,
    model: ModelProvenance,
    endpoint_sha256: String,
}

impl VisualManifest {
    fn new(index: &SourceIndex, dataset: &VisualDataset, first_sense: u32, count: u32, config: &ModelConfig) -> Result<Self> {
        validate_window(first_sense, count)?;
        Ok(Self {
            contract: CONTRACT.into(),
            baseline: index.baseline.clone(),
            catalogue_sha256: index.catalogue_sha256.clone(),
            methodology_sha256: dataset.methodology.definition_sha256.clone(),
            first_sense,
            count,
            model: config.provenance_for(Stage::VisualRepresentation),
            endpoint_sha256: config.endpoint_digest(),
        })
    }

    fn validate(&self, index: &SourceIndex, dataset: &VisualDataset) -> Result<()> {
        validate_window(self.first_sense, self.count)?;
        if self.contract != CONTRACT
            || self.baseline != index.baseline
            || self.catalogue_sha256 != index.catalogue_sha256
            || self.methodology_sha256 != dataset.methodology.definition_sha256
        {
            return Err(CompilerError::RefinementInvariant(
                "visual workspace does not match current canonical inputs or methodology".into(),
            ));
        }
        Ok(())
    }

    fn checkpoint_key(&self, input_sha256: &str, methodology: &VisualMethodology) -> Result<String> {
        fingerprint(&(
            CONTRACT,
            &self.model,
            &self.endpoint_sha256,
            input_sha256,
            prompt::SYSTEM,
            visual::response_schema(methodology),
        ))
    }
}

fn validate_window(first_sense: u32, count: u32) -> Result<u32> {
    if first_sense == 0 || count == 0 || count > MAX_BATCH_RECORDS {
        return Err(CompilerError::Usage(format!(
            "visual enrichment requires a positive first sense ID and count from 1 to {MAX_BATCH_RECORDS}"
        )));
    }
    first_sense.checked_add(count - 1).ok_or_else(|| {
        CompilerError::Usage("visual sense window exceeds the identity domain".into())
    })
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VisualProgress {
    reason: PendingReason,
    attempts: u32,
}

#[derive(Default, Serialize)]
pub struct VisualRunReport {
    targets: usize,
    retained: usize,
    resumed: usize,
    proposed: usize,
    unresolved: usize,
    retry_pending: usize,
    circuit_deferred: usize,
}

fn dataset_for(dictionary: &Dictionary) -> Result<VisualDataset> {
    let mut dataset = if let Some(dataset) = &dictionary.visual {
        dataset.clone()
    } else {
        let directory = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/visual");
        let mut registry = visual::read_dataset(&directory)?;
        registry.assessments.clear();
        registry
    };
    dataset.canonicalize();
    dataset.verify_fingerprints(&dictionary.entries, sha256_hex, normalize_pronunciation)?;
    Ok(dataset)
}

fn targets<'a>(dictionary: &'a Dictionary, manifest: &VisualManifest) -> Result<Vec<(&'a LexicalEntry, SenseId)>> {
    let last_sense = validate_window(manifest.first_sense, manifest.count)?;
    let range = manifest.first_sense..=last_sense;
    let mut targets = Vec::new();
    for entry in &dictionary.entries {
        for sense in &entry.senses {
            if range.contains(&sense.id.get()) {
                targets.push((entry, sense.id));
            }
        }
    }
    targets.sort_unstable_by_key(|(_, sense_id)| *sense_id);
    Ok(targets)
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct VisualCheckpoint {
    ordinal: u32,
    discovery_sha256: String,
    proposal: VisualProposal,
}

fn read_proposal(
    stages: &RecordStages<'_>,
    key: &str,
    input_sha256: &str,
    manifest: &VisualManifest,
    entry: &LexicalEntry,
    sense_id: SenseId,
) -> Result<Option<VisualCheckpoint>> {
    let Some(record) = stages.read::<VisualCheckpoint>(Stage::VisualRepresentation, key)? else {
        return Ok(None);
    };
    let proposal = &record.proposal;
    if proposal.entry_id != entry.id
        || proposal.sense_id != sense_id
        || proposal.input_sha256 != input_sha256
        || proposal.model_provenance != manifest.model
        || proposal.proposal_sha256 != fingerprint(&proposal.draft)?
        || record.ordinal == 0
    {
        return Err(CompilerError::CheckpointCorrupt {
            path: stages.path(Stage::VisualRepresentation),
        });
    }
    Ok(Some(record))
}

fn replay_completed(
    checkpoints: &Checkpoints,
    manifest: &VisualManifest,
    targets: &[(&LexicalEntry, SenseId)],
    dataset: &mut VisualDataset,
) -> Result<BTreeSet<SenseId>> {
    let existing: BTreeSet<_> = dataset.assessments.iter().map(|record| record.sense_id).collect();
    let mut saved = Vec::new();
    for &(entry, sense_id) in targets {
        if existing.contains(&sense_id) {
            continue;
        }
        let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation)?;
        let input_sha256 = sha256_hex(&input.fingerprint_bytes());
        let key = manifest.checkpoint_key(&input_sha256, &dataset.methodology)?;
        let stages = checkpoints.stages(sense_id.get());
        if let Some(record) = read_proposal(&stages, &key, &input_sha256, manifest, entry, sense_id)? {
            saved.push((entry, record));
        }
    }
    saved.sort_unstable_by_key(|(_, record)| record.ordinal);
    let mut completed = BTreeSet::new();
    for (index, (entry, record)) in saved.into_iter().enumerate() {
        let proposal = &record.proposal;
        let input = VisualInput::from_entry(entry, proposal.sense_id, &dataset.methodology, normalize_pronunciation)?;
        let discovery = dataset.discover(&input)?;
        if record.ordinal as usize != index + 1
            || record.discovery_sha256 != fingerprint(&discovery)?
            || !completed.insert(proposal.sense_id)
        {
            return Err(CompilerError::CheckpointCorrupt {
                path: checkpoints.stages(proposal.sense_id.get()).path(Stage::VisualRepresentation),
            });
        }
        discovery.validate_references(&proposal.draft)?;
        dataset.apply_proposal(entry, proposal, sha256_hex, normalize_pronunciation)?;
    }
    Ok(completed)
}

pub fn enrich(
    index: Rc<SourceIndex>,
    directory: &Path,
    source_root: &Path,
    workspace: &Path,
    first_sense: u32,
    count: u32,
) -> Result<VisualRunReport> {
    let mut dataset = dataset_for(&index.dictionary)?;
    let config = ModelConfig::from_env()?;
    let manifest = VisualManifest::new(&index, &dataset, first_sense, count, &config)?;
    let checkpoints = Checkpoints::open(workspace, directory, source_root, &manifest)?;
    index.ensure_current(directory, source_root)?;
    let targets = targets(&index.dictionary, &manifest)?;
    let existing: BTreeSet<_> = dataset.assessments.iter().map(|record| record.sense_id).collect();
    let completed = replay_completed(&checkpoints, &manifest, &targets, &mut dataset)?;
    let mut ordinal = completed.len() as u32;
    let runtime = Builder::new_current_thread().enable_all().build()
        .map_err(|source| CompilerError::RefinementRuntime { source })?;
    let inference = Inference::new(config, Rc::clone(&index))?;
    let mut report = VisualRunReport { targets: targets.len(), resumed: completed.len(), ..Default::default() };
    let mut circuit_open = false;
    for (entry, sense_id) in targets {
        if existing.contains(&sense_id) {
            report.retained += 1;
            continue;
        }
        if completed.contains(&sense_id) {
            continue;
        }
        let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation)?;
        let input_sha256 = sha256_hex(&input.fingerprint_bytes());
        let key = manifest.checkpoint_key(&input_sha256, &dataset.methodology)?;
        let stages = checkpoints.stages(sense_id.get());
        let previous = stages.read::<VisualProgress>(Stage::VisualProgress, &key)?;
        if previous.as_ref().is_some_and(|progress| progress.reason == PendingReason::VisualUnresolved) {
            report.unresolved += 1;
            continue;
        }
        if circuit_open {
            report.circuit_deferred += 1;
            continue;
        }
        let discovery = dataset.discover(&input)?;
        let discovery_sha256 = fingerprint(&discovery)?;
        let mut result = runtime.block_on(inference.propose_visual(
            &dataset, &discovery, entry, sense_id, &input, &input_sha256,
        ))?;
        result.add_previous_attempts(previous.as_ref().map_or(0, |progress| progress.attempts));
        match result {
            Enrichment::Complete { value } => {
                dataset.apply_proposal(entry, &value, sha256_hex, normalize_pronunciation)?;
                ordinal += 1;
                let record = VisualCheckpoint { ordinal, discovery_sha256, proposal: value };
                stages.write(Stage::VisualRepresentation, &key, &record)?;
                report.proposed += 1;
            }
            Enrichment::Pending { reason: PendingReason::CircuitOpen, .. } => {
                circuit_open = true;
                report.circuit_deferred += 1;
            }
            Enrichment::Pending { reason, attempts } => {
                stages.save_visual_progress(&key, &VisualProgress { reason, attempts })?;
                if reason == PendingReason::VisualUnresolved {
                    report.unresolved += 1;
                } else {
                    report.retry_pending += 1;
                }
            }
            Enrichment::Partial { .. } => {
                return Err(CompilerError::RefinementInvariant("partial visual record".into()));
            }
        }
    }
    index.ensure_current(directory, source_root)?;
    Ok(report)
}

fn ensure_detached_output(output: &Path, directory: &Path, source_root: &Path, workspace: &Path) -> Result<()> {
    let parent = output.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    let parent = parent.canonicalize().map_err(|error| io_error(parent, error))?;
    for input in [directory, source_root, workspace] {
        let input = input.canonicalize().map_err(|error| io_error(input, error))?;
        if parent.starts_with(input) {
            return Err(CompilerError::Usage("visual materialization requires a new detached output directory".into()));
        }
    }
    Ok(())
}

pub fn materialize(
    index: &SourceIndex,
    directory: &Path,
    source_root: &Path,
    workspace: &Path,
    output: &Path,
) -> Result<usize> {
    ensure_detached_output(output, directory, source_root, workspace)?;
    let mut dataset = dataset_for(&index.dictionary)?;
    let manifest: VisualManifest = read_json(&workspace.join("run.json"))?;
    manifest.validate(index, &dataset)?;
    let checkpoints = Checkpoints::open(workspace, directory, source_root, &manifest)?;
    let targets = targets(&index.dictionary, &manifest)?;
    let count = replay_completed(&checkpoints, &manifest, &targets, &mut dataset)?.len();
    dataset.canonicalize();
    dataset.verify_fingerprints(&index.dictionary.entries, sha256_hex, normalize_pronunciation)?;
    let mut dictionary = index.dictionary.clone();
    dictionary.visual = Some(dataset);
    index.ensure_current(directory, source_root)?;
    dictionary.canonicalize();
    fs::create_dir(output).map_err(|error| io_error(output, error))?;
    let result = (|| -> Result<()> {
        editorial::write_export(dictionary.clone(), output)?;
        index.ensure_current(directory, source_root)?;
        if editorial::load(output, None)? != dictionary {
            return Err(CompilerError::RefinementInvariant(
                "detached visual output does not round-trip to the materialized dictionary".into(),
            ));
        }
        Ok(())
    })();
    if let Err(error) = result {
        let _ = fs::remove_dir_all(output);
        return Err(error);
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use std::{env, path::PathBuf, process, time::{SystemTime, UNIX_EPOCH}};

    use serde_json::json;
    use zipeek_data_protocol::LexicalEntryId;

    use super::*;

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
            let path = env::temp_dir().join(format!("zipeek-visual-replay-{}-{timestamp}", process::id()));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn entry(id: u32) -> LexicalEntry {
        serde_json::from_value(json!({
            "id": id,
            "simplified": "狗",
            "traditional": "狗",
            "pinyin": "gou3",
            "kind": "word",
            "senses": [{"id": id, "glosses": ["domestic dog"]}],
            "review_status": "pending"
        })).unwrap()
    }

    fn save_completion(
        checkpoints: &Checkpoints,
        manifest: &VisualManifest,
        dataset: &mut VisualDataset,
        entry: &LexicalEntry,
        draft: VisualDraft,
        ordinal: u32,
    ) {
        let sense_id = entry.senses[0].id;
        let input = VisualInput::from_entry(entry, sense_id, &dataset.methodology, normalize_pronunciation).unwrap();
        let input_sha256 = sha256_hex(&input.fingerprint_bytes());
        let key = manifest.checkpoint_key(&input_sha256, &dataset.methodology).unwrap();
        let discovery = dataset.discover(&input).unwrap();
        let draft = VisualAssessmentDraft {
            outcome: VisualAssessmentOutcome::Representable,
            rationale: "A recognizable dog".into(),
            representations: vec![draft],
        };
        discovery.validate_references(&draft).unwrap();
        let record = VisualCheckpoint {
            ordinal,
            discovery_sha256: fingerprint(&discovery).unwrap(),
            proposal: VisualProposal {
                entry_id: entry.id,
                sense_id,
                input_sha256,
                proposal_sha256: fingerprint(&draft).unwrap(),
                model_provenance: manifest.model.clone(),
                draft,
            },
        };
        dataset.apply_proposal(entry, &record.proposal, sha256_hex, normalize_pronunciation).unwrap();
        checkpoints.stages(sense_id.get()).write(Stage::VisualRepresentation, &key, &record).unwrap();
    }

    #[test]
    fn visual_replay_preserves_registry_dependencies_when_lower_sense_completes_later() {
        let directory = TestDirectory::new();
        let data = directory.0.join("data");
        let sources = directory.0.join("sources");
        fs::create_dir(&data).unwrap();
        fs::create_dir(&sources).unwrap();
        let mut baseline = visual::read_dataset(&Path::new(env!("CARGO_MANIFEST_DIR")).join("data/visual")).unwrap();
        baseline.canonicalize();
        let manifest = VisualManifest {
            contract: CONTRACT.into(),
            baseline: Baseline { canonical_sha256: "a".repeat(64), source_sha256: BTreeMap::new() },
            catalogue_sha256: BTreeMap::new(),
            methodology_sha256: baseline.methodology.definition_sha256.clone(),
            first_sense: 1,
            count: 2,
            model: ModelProvenance { provider: "fixture".into(), model: "fixture-model".into() },
            endpoint_sha256: "b".repeat(64),
        };
        let checkpoints = Checkpoints::open(&directory.0.join("workspace"), &data, &sources, &manifest).unwrap();
        let first = entry(1);
        let second = entry(2);
        assert_eq!(first.id, LexicalEntryId::new(1).unwrap());
        let mut expected = baseline.clone();
        let mut draft = VisualDraft {
            representation_kind: RepresentationKind::Object,
            interpretation: VisualInterpretation::Standalone,
            visual_subject: "An adult domestic dog".into(),
            existing_family_ids: Vec::new(),
            proposed_families: vec![VisualFamilyDraft {
                label: "Domestic dog".into(),
                definition: "Visually confusable domestic dog depictions".into(),
            }],
            rationale: "The dog is visible".into(),
        };
        save_completion(&checkpoints, &manifest, &mut expected, &second, draft.clone(), 1);
        draft.proposed_families.clear();
        draft.existing_family_ids = vec![expected.families[0].family_id.clone()];
        save_completion(&checkpoints, &manifest, &mut expected, &first, draft, 2);
        let targets = [(&first, first.senses[0].id), (&second, second.senses[0].id)];
        let completed = replay_completed(&checkpoints, &manifest, &targets, &mut baseline).unwrap();
        assert_eq!(completed.len(), 2);
        assert_eq!(baseline, expected);
        assert_eq!(baseline.families.len(), 1);
        assert_eq!(baseline.representations.len(), 1);
    }
}
