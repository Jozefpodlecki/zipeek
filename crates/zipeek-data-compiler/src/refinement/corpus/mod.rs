mod error;
mod windows;
pub(super) mod workspace;

use std::{fs, path::Path, rc::Rc, time::Instant};

use serde_json::{Value, json};

use crate::{
    digest::sha256_hex,
    editorial::load,
    error::{CompilerError, Result},
    jsonl::{io_error, write_json},
    lookup::SourceIndex,
};

use super::{
    candidate::accept_prepared,
    generation::{
        ExampleReservations, PreviousExamples, Runner, reserve_incomplete_examples,
        reserve_stage_examples,
    },
    identity::review,
    materialization::CandidateStore,
    proposal::{decode_batch, prepare_bytes, prepare_collection},
    reconciliation::Reconciliation,
};
pub use error::CorpusError;
use windows::Progress;
use workspace::Workspace;

fn reserve_completed_examples(
    progress: &Progress,
    include_committed: bool,
) -> Result<ExampleReservations> {
    let mut reservations = ExampleReservations::default();
    if !include_committed && progress.pending_enrichment == 0 {
        return Ok(reservations);
    }
    for file in &progress.files {
        let bytes = fs::read(&file.path).map_err(|source| io_error(&file.path, source))?;
        if sha256_hex(&bytes) != file.sha256 {
            return Err(CorpusError::ChangedBatch {
                path: file.path.clone(),
            }
            .into());
        }
        let batch = decode_batch(&bytes, file.kind)?;
        let directory = file
            .path
            .parent()
            .ok_or_else(|| CorpusError::ChangedBatch {
                path: file.path.clone(),
            })?;
        for proposal in batch.entries {
            let owner = Reconciliation::proposal_sources(&proposal.entry)
                .first()
                .copied()
                .ok_or(CorpusError::NoProposals)?;
            if include_committed {
                reservations.reserve(owner, proposal.examples());
            }
            if proposal.examples.is_pending() {
                reserve_stage_examples(directory, owner, &mut reservations)?;
            }
        }
    }
    Ok(reservations)
}

fn materialize_completed(
    workspace: &Workspace,
    index: &SourceIndex,
    progress: &Progress,
) -> Result<CandidateStore> {
    let mut store = CandidateStore::open(
        &workspace.root.join("candidates"),
        index,
        &workspace.manifest.reconciliation_sha256,
    )?;
    for file in &progress.files {
        let bytes = fs::read(&file.path).map_err(|source| io_error(&file.path, source))?;
        if sha256_hex(&bytes) != file.sha256 {
            return Err(CorpusError::ChangedBatch {
                path: file.path.clone(),
            }
            .into());
        }
        let batch = decode_batch(&bytes, file.kind)?;
        if batch.entries.iter().any(|proposal| {
            Reconciliation::proposal_sources(&proposal.entry)
                .first()
                .is_some_and(|owner| !store.contains(*owner))
        }) {
            prepare_bytes(
                &serde_json::to_vec(&batch).map_err(CompilerError::Serialization)?,
                index,
            )?;
        }
        for proposal in batch.entries {
            let owner = Reconciliation::proposal_sources(&proposal.entry)
                .first()
                .copied()
                .ok_or(CorpusError::NoProposals)?;
            workspace
                .reconciliation
                .validate_member_forms(index, owner, &proposal.entry)?;
            store.publish(owner, &proposal)?;
        }
    }
    Ok(store)
}

pub fn materialize(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let _lock = workspace.lock()?;
    let index = workspace.load_index(sources)?;
    let progress = Progress::scan(&workspace, &workspace.reconciliation)?;
    let _store = materialize_completed(&workspace, &index, &progress)?;
    workspace.ensure_active(data)?;
    Ok(progress.summary(&workspace))
}

pub fn enrich(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let _lock = workspace.lock()?;
    let progress = Progress::scan(&workspace, &workspace.reconciliation)?;
    if progress.pending_enrichment == 0 {
        return Ok(progress.summary(&workspace));
    }
    let index = Rc::new(workspace.load_index(sources)?);
    let runner = Runner::new(index, Rc::clone(&workspace.reconciliation), None)?;
    let mut reservations = reserve_completed_examples(&progress, true)?;
    if let Some(range) = progress.next {
        reserve_incomplete_examples(
            &range.path(&workspace),
            range.first..=range.last(),
            &mut reservations,
        )?;
    }
    let mut previous = PreviousExamples::default();
    for range in workspace
        .ranges()
        .take_while(|range| range.last() <= progress.completed_records)
    {
        workspace.ensure_active(data)?;
        let directory = range.path(&workspace);
        runner.enrich_window(
            &workspace.baseline(),
            sources,
            &directory,
            range.first,
            range.count,
            &previous,
            &mut reservations,
        )?;
        let path = directory.join("complete.json");
        let bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
        let prefix = format!(
            "{}:{}",
            previous.prefix_sha256.as_deref().unwrap_or(""),
            sha256_hex(&bytes)
        );
        previous.prefix_sha256 = Some(sha256_hex(prefix.as_bytes()));
    }
    workspace.ensure_active(data)?;
    Ok(Progress::scan(&workspace, &workspace.reconciliation)?.summary(&workspace))
}

pub fn init(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::init(root, data, sources)?;
    Ok(Progress::scan(&workspace, &workspace.reconciliation)?.summary(&workspace))
}

pub fn reset(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::reset(root, data, sources)?;
    Ok(Progress::scan(&workspace, &workspace.reconciliation)?.summary(&workspace))
}

pub fn status(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let mut summary = Progress::scan(&workspace, &workspace.reconciliation)?.summary(&workspace);
    summary["publication"] = CandidateStore::status(&workspace.root.join("candidates"))?;
    Ok(summary)
}

pub fn refine(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::init(root, data, sources)?;
    let _lock = workspace.lock()?;
    let index = Rc::new(workspace.load_index(sources)?);
    let reconciliation = Rc::clone(&workspace.reconciliation);
    reconciliation.log_summary();
    let mut progress = Progress::scan(&workspace, &reconciliation)?;
    let store = materialize_completed(&workspace, &index, &progress)?;
    if progress.next.is_none() {
        return Ok(progress.summary(&workspace));
    }
    let reservations = reserve_completed_examples(&progress, false)?;
    progress
        .previous
        .sentences
        .extend(reservations.sentences().cloned());
    let runner = Runner::new(Rc::clone(&index), Rc::clone(&reconciliation), Some(store))?;
    let baseline = workspace.baseline();
    let started = Instant::now();
    let mut fresh_records = 0usize;
    let mut fresh_candidates = 0usize;
    while let Some(range) = progress.next {
        workspace.ensure_active(data)?;
        tracing::info!(
            first = range.first,
            last = range.last(),
            completed = progress.completed_records,
            total = workspace.manifest.record_count,
            proposed = progress.proposed_entries,
            deferred = progress.deferred_records,
            "Starting next fresh-corpus window"
        );
        let report = runner
            .run_window(
                &baseline,
                sources,
                &range.path(&workspace),
                &workspace.root.join("candidates"),
                range.first,
                range.count,
                &progress.previous,
            )
            .map_err(|source| match source {
                CompilerError::RefinementCancelled => CompilerError::RefinementCancelled,
                source => CorpusError::WindowFailed {
                    first: range.first,
                    last: range.last(),
                    source: Box::new(source),
                }
                .into(),
            })?;
        fresh_records += report.fresh_records;
        fresh_candidates += report.fresh_candidates;
        progress.complete(&workspace, &reconciliation, range, report)?;
        let elapsed = started.elapsed().as_secs_f64().max(0.001);
        let source_records_per_second = fresh_records as f64 / elapsed;
        let entities_per_second = fresh_candidates as f64 / elapsed;
        let estimated_remaining_seconds = (source_records_per_second > 0.0).then(|| {
            f64::from(workspace.manifest.record_count - progress.completed_records)
                / source_records_per_second
        });
        tracing::info!(completed = progress.completed_records, total = workspace.manifest.record_count,
            proposed = progress.proposed_entries, deferred = progress.deferred_records,
            pending_enrichment = progress.pending_enrichment, source_records_per_second, entities_per_second,
            fresh_records, fresh_candidates, estimated_remaining_seconds = ?estimated_remaining_seconds,
            "Fresh-corpus window checkpoint committed");
    }
    workspace.ensure_active(data)?;
    Ok(progress.summary(&workspace))
}

pub fn validate(root: &Path, data: &Path, sources: &Path) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let _lock = workspace.lock()?;
    let index = workspace.load_index(sources)?;
    let progress = Progress::scan(&workspace, &workspace.reconciliation)?;
    if progress.files.is_empty() {
        return Err(CorpusError::NoProposals.into());
    }
    let digest = progress.review_digest(&workspace)?;
    let prepared = prepare_collection(&progress.files, &index, &digest)?;
    index.ensure_current(&workspace.baseline(), sources)?;
    workspace.ensure_active(data)?;
    Ok(
        json!({"progress":progress.summary(&workspace), "review_sha256":digest,
        "validation":prepared.summary, "active_canonical_written":false}),
    )
}

pub fn accept(
    root: &Path,
    data: &Path,
    sources: &Path,
    output: &Path,
    reviewed_digest: &str,
) -> Result<Value> {
    let workspace = Workspace::open(root, data, sources)?;
    let _lock = workspace.lock()?;
    let index = workspace.load_index(sources)?;
    let progress = Progress::scan(&workspace, &workspace.reconciliation)?;
    if progress.files.is_empty() {
        return Err(CorpusError::NoProposals.into());
    }
    let digest = progress.review_digest(&workspace)?;
    if digest != reviewed_digest {
        return Err(CorpusError::ReviewDigestMismatch { expected: digest }.into());
    }
    let output = workspace.candidate_output(output, data, sources)?;
    let prepared = prepare_collection(&progress.files, &index, &digest)?;
    workspace.ensure_active(data)?;
    let result = accept_prepared(
        &index,
        &workspace.baseline(),
        sources,
        &output,
        &prepared,
        reviewed_digest,
    )?;
    let original = load(data, None)?;
    let mappings = review(&original, &index, &workspace.reconciliation)?;
    write_json(&output.join("identity-review.json"), &mappings)?;
    if let Err(error) = workspace.ensure_active(data) {
        let _ = fs::remove_dir_all(&output);
        return Err(error);
    }
    Ok(
        json!({"progress":progress.summary(&workspace), "candidate":result,
        "legacy_identities_reserved":true, "active_replacement_authorized":false, "identity_review":"identity-review.json", "active_canonical_written":false}),
    )
}
