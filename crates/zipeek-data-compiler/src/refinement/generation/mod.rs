use tokio::runtime::Runtime;
mod checkpoint;
mod config;
mod evidence;
pub(super) mod examples;
mod inference;
mod lexical;
mod plan;
mod preflight;

pub use preflight::refine_check;
mod scheduler;
mod schema;
mod visual;
pub use visual::{enrich as visual_enrich, materialize as visual_materialize};

use std::{
    cell::{Cell, RefCell},
    collections::BTreeSet,
    fs,
    ops::RangeInclusive,
    path::{Path, PathBuf},
    rc::Rc,
    time::Instant,
};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use zipeek_ai_client::ToolMessage;

use serde_json::Value;
use zipeek_data_protocol::ModelProvenance;

use crate::{
    digest::sha256_hex,
    error::{CompilerError, Result},
    jsonl::io_error,
    lookup::SourceIndex,
};

use super::materialization::CandidateStore;
use super::proposal::{Batch, MAX_PROPOSALS_PER_BATCH, Proposal, invalid, prepare_bytes};
use super::reconciliation::{Reconciliation, ReconciliationError, ReconciliationIssue};
use super::revisions::{load_enrichment, publish_enrichment};
use super::workflow::{Stage, lexical_rejection_reason};
use checkpoint::{Checkpoints, Manifest, Outcome, encode_json};
pub use checkpoint::{WindowActivity, window_activity};
pub use config::ModelConfig;
use inference::{Generated, Inference};
use plan::{DeferralReason, Plan, plan};
use scheduler::OrderedBatch;
use tokio::runtime::Builder;
use tracing::Instrument;

const MAX_CONSECUTIVE_MODEL_REJECTIONS: usize = 3;

pub const MAX_BATCH_RECORDS: u32 = MAX_PROPOSALS_PER_BATCH as u32;
pub use checkpoint::{reserve_incomplete_examples, reserve_stage_examples};
pub use examples::{ExampleReservations, PreviousExamples};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeferredRecord {
    pub record_id: u32,
    pub reason: DeferralReason,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedRecord {
    pub record_id: u32,
    pub owner: u32,
}

#[derive(Debug, Serialize)]
pub struct RunReport {
    status: &'static str,
    pub batch: Option<PathBuf>,
    pub proposed_entries: usize,
    pub already_accounted: Vec<u32>,
    pub deferred: Vec<DeferredRecord>,
    pub linked: Vec<LinkedRecord>,
    resumed_records: usize,
    pub fresh_records: usize,
    pub fresh_candidates: usize,
    research_tool_calls: usize,
    validation: Option<Value>,
    active_canonical_written: bool,
}

pub struct Runner {
    index: Rc<SourceIndex>,
    reconciliation: Rc<Reconciliation>,
    reconciliation_sha256: String,
    inference: Inference,
    runtime: Runtime,
    model: ModelProvenance,
    endpoint_sha256: String,
    consecutive_model_rejections: Cell<usize>,
    candidate_store: RefCell<Option<CandidateStore>>,
}

pub fn classifier_inference<T: DeserializeOwned>(
    index: Rc<SourceIndex>,
    config: ModelConfig,
    schema: Value,
    messages: Vec<ToolMessage>,
    validate: impl Fn(&T) -> Result<()>,
) -> Result<T> {
    let inference = Inference::new(config, index)?;
    let runtime = Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|source| CompilerError::RefinementRuntime { source })?;
    runtime.block_on(inference.structured_validated(
        Stage::Classifiers,
        schema,
        messages,
        1800,
        validate,
    ))
}

pub fn refine(
    index: Rc<SourceIndex>,
    directory: &Path,
    source_root: &Path,
    output: &Path,
    start: u32,
    count: u32,
) -> Result<Value> {
    let reconciliation = Rc::new(Reconciliation::build(&index)?);
    let runner = Runner::new(index, reconciliation, None)?;
    let report = runner.run_window(
        directory,
        source_root,
        output,
        &output.join("candidates"),
        start,
        count,
        &PreviousExamples::default(),
    )?;
    serde_json::to_value(report).map_err(CompilerError::Serialization)
}

impl Runner {
    pub fn enrich_window(
        &self,
        directory: &Path,
        source_root: &Path,
        output: &Path,
        start: u32,
        count: u32,
        previous: &PreviousExamples,
        reservations: &mut ExampleReservations,
    ) -> Result<bool> {
        let path = output.join("batch.json");
        if !path
            .try_exists()
            .map_err(|source| io_error(&path, source))?
        {
            return Ok(false);
        }
        let base_bytes = fs::read(&path).map_err(|source| io_error(&path, source))?;
        let base: Batch =
            serde_json::from_slice(&base_bytes).map_err(CompilerError::ProposalDecode)?;
        let original = base.entries.clone();
        let effective = load_enrichment(output, base, &sha256_hex(&base_bytes))?;
        let mut batch = effective.batch.clone();
        if !batch.entries.iter().any(Proposal::pending_enrichment) {
            return Ok(false);
        }
        let manifest = Manifest::new(
            self.index.baseline.clone(),
            self.index.catalogue_sha256.clone(),
            self.reconciliation_sha256.clone(),
            start,
            count,
            self.model.clone(),
            self.endpoint_sha256.clone(),
        );
        let checkpoints = Checkpoints::open(output, directory, source_root, &manifest)?;
        self.runtime.block_on(async {
            tokio::select! {
                result = async {
                    {
                        let checkpoints = &checkpoints;
                        let mut jobs = OrderedBatch::new(batch.entries.iter_mut().map(|proposal| async move {
                            let owner = Reconciliation::proposal_sources(&proposal.entry).first().copied()
                                .ok_or_else(|| invalid("candidate lacks source owner"))?;
                            self.inference.enrich_difficulty(&self.index, &checkpoints.stages(owner), proposal).await
                        }), self.inference.concurrency());
                        while let Some(result) = jobs.next().await {
                            result?;
                        }
                    }
                    for (position, proposal) in batch.entries.iter_mut().enumerate() {
                        if !proposal.examples.is_pending() {
                            continue;
                        }
                        let owner = Reconciliation::proposal_sources(&proposal.entry).first().copied()
                            .ok_or_else(|| invalid("candidate lacks source owner"))?;
                        let history = previous.enrichment_history(reservations, owner);
                        self.inference.enrich_examples(&self.index, &checkpoints.stages(owner), &original[..position], history, proposal).await?;
                        reservations.reserve(owner, proposal.examples());
                    }
                    Ok::<(), CompilerError>(())
                } => result,
                signal = tokio::signal::ctrl_c() => {
                    signal.map_err(|source| CompilerError::RefinementRuntime { source })?;
                    Err(CompilerError::RefinementCancelled)
                }
            }
        })?;
        let bytes = encode_json(&batch)?;
        prepare_bytes(&bytes, &self.index)?;
        self.index.ensure_current(directory, source_root)?;
        publish_enrichment(output, effective, batch)
    }

    pub fn new(
        index: Rc<SourceIndex>,
        reconciliation: Rc<Reconciliation>,
        candidate_store: Option<CandidateStore>,
    ) -> Result<Self> {
        let reconciliation_sha256 = reconciliation.digest()?;
        let config = ModelConfig::from_env()?;
        let model = config.provenance();
        let endpoint_sha256 = config.endpoint_digest();
        tracing::info!(model = %config.model, endpoint_sha256 = %endpoint_sha256,
            reconciliation_sha256 = %reconciliation_sha256,
            streaming = config.tool_options.streaming, reasoning = ?config.tool_options.reasoning,
            require_initial_tool = config.tool_options.require_initial_tool,
            tool_tokens = ?config.tool_options.max_completion_tokens,
            concurrency = config.concurrency, research_mode = ?config.research_mode,
            enrichment_mode = ?config.enrichment_mode,
            structured_tokens_override = ?config.output_tokens,
            context_window_tokens = config.context_budget.window_tokens,
            context_reserve_tokens = config.context_budget.reserve_tokens,
            "Starting dictionary refinement");
        let inference = Inference::new(config, Rc::clone(&index))?;
        let runtime = Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|source| CompilerError::RefinementRuntime { source })?;
        Ok(Self {
            index,
            reconciliation,
            reconciliation_sha256,
            inference,
            runtime,
            model,
            endpoint_sha256,
            consecutive_model_rejections: Cell::new(0),
            candidate_store: RefCell::new(candidate_store),
        })
    }

    pub fn run_window(
        &self,
        directory: &Path,
        source_root: &Path,
        output: &Path,
        candidates: &Path,
        start: u32,
        count: u32,
        previous: &PreviousExamples,
    ) -> Result<RunReport> {
        if start == 0 || !(1..=MAX_BATCH_RECORDS).contains(&count) {
            return Err(CompilerError::RefinementRange { start, count });
        }
        let end = start
            .checked_add(count - 1)
            .ok_or(CompilerError::RefinementRange { start, count })?;
        if self.index.record(1, end).is_none() {
            return Err(CompilerError::RefinementRange { start, count });
        }
        tracing::info!(start, end, count, output = %output.display(), "Refining source window");
        let manifest = Manifest::new(
            self.index.baseline.clone(),
            self.index.catalogue_sha256.clone(),
            self.reconciliation_sha256.clone(),
            start,
            count,
            self.model.clone(),
            self.endpoint_sha256.clone(),
        );
        let checkpoints = Checkpoints::open(output, directory, source_root, &manifest)?;
        if self.candidate_store.borrow().is_none() {
            *self.candidate_store.borrow_mut() = Some(CandidateStore::open(
                candidates,
                &self.index,
                &self.reconciliation_sha256,
            )?);
        }
        let mut publication = self.candidate_store.borrow_mut();
        let store = publication
            .as_mut()
            .ok_or_else(|| invalid("candidate publication not initialized"))?;
        self.runtime.block_on(async {
            tokio::select! {
                result = run(&self.index, &self.reconciliation, directory, source_root, &self.inference, &checkpoints, start..=end, previous, &self.consecutive_model_rejections, store) => result,
                signal = tokio::signal::ctrl_c() => {
                    signal.map_err(|source| CompilerError::RefinementRuntime { source })?;
                    Err(CompilerError::RefinementCancelled)
                }
            }
        })
    }
}

async fn run(
    index: &SourceIndex,
    reconciliation: &Reconciliation,
    directory: &Path,
    source_root: &Path,
    inference: &Inference,
    checkpoints: &Checkpoints,
    ordinals: RangeInclusive<u32>,
    previous_examples: &PreviousExamples,
    consecutive_model_rejections: &Cell<usize>,
    store: &mut CandidateStore,
) -> Result<RunReport> {
    let mut batch = Batch {
        baseline: index.baseline.clone(),
        entries: Vec::new(),
    };
    let mut accounted = Vec::new();
    let mut deferred = Vec::new();
    let mut linked = Vec::new();
    let mut tool_calls = 0usize;
    let mut resumed = 0usize;
    let started = Instant::now();
    let mut fresh_records = 0usize;
    let mut fresh_candidates = 0usize;
    let mut prepared = OrderedBatch::new(
        ordinals.map(|ordinal| async move {
            (
                ordinal,
                prepare_record(index, reconciliation, inference, checkpoints, ordinal).await,
            )
        }),
        inference.concurrency(),
    );
    while let Some((ordinal, result)) = prepared.next().await {
        let (mut outcome, is_resumed) = match result {
            Ok((outcome, is_resumed)) => {
                if is_resumed {
                    resumed += 1;
                } else if matches!(
                    &outcome,
                    Outcome::Proposed { .. }
                        | Outcome::Deferred {
                            reason: DeferralReason::ModelDecision { .. }
                                | DeferralReason::GroupReview {
                                    issue: ReconciliationIssue::AbbreviationScope
                                },
                            ..
                        }
                ) {
                    consecutive_model_rejections.set(0);
                }
                (outcome, is_resumed)
            }
            Err(error) if lexical_rejection_reason(&error).is_some() => {
                let count = consecutive_model_rejections.get().saturating_add(1);
                consecutive_model_rejections.set(count);
                if count >= MAX_CONSECUTIVE_MODEL_REJECTIONS {
                    return Err(CompilerError::RecordInference {
                        record_id: ordinal,
                        source: Box::new(CompilerError::RepeatedModelRejections {
                            count,
                            source: Box::new(error),
                        }),
                    });
                }
                tracing::warn!(record_id = ordinal, consecutive_model_rejections = count, error = %error,
                    "Record deferred after bounded model-output repair; no proposal accepted");
                let reason = lexical_rejection_reason(&error)
                    .ok_or_else(|| invalid("classified lexical rejection lacks reason"))?;
                (
                    Outcome::Deferred {
                        record_id: ordinal,
                        reason: DeferralReason::ModelRepairExhausted {
                            stage: Stage::Lexical,
                            reason,
                        },
                    },
                    false,
                )
            }
            Err(source) => {
                if matches!(&source, CompilerError::StructuredDeadline { .. })
                    || matches!(&source, CompilerError::StructuredInference { source, .. }
                        | CompilerError::SupplementaryResearch { source }
                        if source.failure().retryable())
                {
                    tracing::warn!(
                        record_id = ordinal,
                        "Stopping new scheduling; finishing in-flight stage checkpoints before exit"
                    );
                    for (in_flight_record, result) in prepared.finish_in_flight().await {
                        match result {
                            Ok(_) => tracing::info!(
                                record_id = in_flight_record,
                                "In-flight preparation finished; ordered publication awaits resume"
                            ),
                            Err(error) => {
                                tracing::warn!(record_id = in_flight_record, error = %error,
                                "Additional in-flight record failed during controlled shutdown")
                            }
                        }
                    }
                }
                return Err(CompilerError::RecordInference {
                    record_id: ordinal,
                    source: Box::new(source),
                });
            }
        };
        if !is_resumed && let Outcome::Proposed { proposal, .. } = &mut outcome {
            reconciliation.validate_member_forms(index, ordinal, &proposal.entry)?;
            store.publish(ordinal, proposal)?;
            let stages = checkpoints.stages(ordinal);
            if inference.inline_enrichment() || stages.has_enrichment()? {
                inference
                    .enrich(
                        index,
                        &stages,
                        &batch.entries,
                        previous_examples.history(),
                        proposal,
                    )
                    .await?;
            }
        }
        match &outcome {
            Outcome::Accounted { record_id } => {
                if !index.accounted_cedict().contains(record_id) {
                    return Err(invalid(
                        "checkpoint claims an unaccounted source record was already covered",
                    ));
                }
                tracing::info!(record_id, "Record already accounted for");
                accounted.push(*record_id);
            }
            Outcome::Linked { record_id, owner } => {
                reconciliation.validate_link(*record_id, *owner)?;
                tracing::info!(
                    record_id,
                    owner,
                    "Source linked to lexical group; no independent inference"
                );
                linked.push(LinkedRecord {
                    record_id: *record_id,
                    owner: *owner,
                });
            }
            Outcome::Deferred { record_id, reason } => {
                if !reason.matches_group_owner(reconciliation, *record_id)? {
                    return Err(ReconciliationError::OutcomeMismatch {
                        record_id: *record_id,
                    }
                    .into());
                }
                tracing::info!(record_id, reason = %reason, "Record deferred for editorial resolution");
                deferred.push(DeferredRecord {
                    record_id: *record_id,
                    reason: reason.clone(),
                });
            }
            Outcome::Proposed {
                record_id,
                proposal,
                tool_calls: calls,
                tools,
            } => {
                reconciliation.validate_member_forms(index, *record_id, &proposal.entry)?;
                if !valid_research_metadata(*calls, tools) {
                    return Err(invalid(
                        "generated checkpoint contains inconsistent supplementary tool metadata",
                    ));
                }
                let single = Batch {
                    baseline: index.baseline.clone(),
                    entries: vec![proposal.as_ref().clone()],
                };
                prepare_bytes(&encode_json(&single)?, index).map_err(|source| {
                    CompilerError::RecordProposalValidation {
                        record_id: *record_id,
                        source: Box::new(source),
                    }
                })?;
                store.publish(*record_id, proposal)?;
                batch.entries.push(proposal.as_ref().clone());
                tool_calls += *calls;
            }
        }
        if !is_resumed {
            checkpoints.write(&outcome)?;
            fresh_records += 1;
            fresh_candidates += usize::from(matches!(&outcome, Outcome::Proposed { .. }));
        }
        let elapsed = started.elapsed().as_secs_f64().max(0.001);
        let records_per_second = fresh_records as f64 / elapsed;
        let entities_per_second = fresh_candidates as f64 / elapsed;
        let estimated_remaining_seconds = (records_per_second > 0.0).then(|| {
            index
                .cedict_records()
                .len()
                .saturating_sub(ordinal as usize) as f64
                / records_per_second
        });
        tracing::info!(record_id = ordinal, resumed = is_resumed,
            window_proposed = batch.entries.len(), window_deferred = deferred.len(),
            window_linked = linked.len(), records_per_second, entities_per_second,
            estimated_remaining_seconds = ?estimated_remaining_seconds, "Refinement checkpoint recorded");
    }
    tracing::info!(
        proposed_entries = batch.entries.len(),
        resumed_records = resumed,
        research_tool_calls = tool_calls,
        "Finalizing staged batch"
    );
    index.ensure_current(directory, source_root)?;
    let (batch_path, validation) = if batch.entries.is_empty() {
        (None, None)
    } else {
        let bytes = encode_json(&batch)?;
        let prepared = prepare_bytes(&bytes, index)?;
        let path = checkpoints.finish(&bytes)?;
        (Some(path), Some(prepared.summary))
    };
    Ok(RunReport {
        status: "staged_pending_editorial_review",
        batch: batch_path,
        proposed_entries: batch.entries.len(),
        already_accounted: accounted,
        deferred,
        linked,
        resumed_records: resumed,
        fresh_records,
        fresh_candidates,
        research_tool_calls: tool_calls,
        validation,
        active_canonical_written: false,
    })
}

async fn prepare_record(
    index: &SourceIndex,
    reconciliation: &Reconciliation,
    inference: &Inference,
    checkpoints: &Checkpoints,
    ordinal: u32,
) -> Result<(Outcome, bool)> {
    if let Some(outcome) = checkpoints.read(ordinal)? {
        return Ok((outcome, true));
    }
    tracing::info!(record_id = ordinal, "Planning CC-CEDICT record");
    let outcome = match plan(index, reconciliation, ordinal).map_err(|source| {
        CompilerError::RecordPlanning {
            record_id: ordinal,
            source: Box::new(source),
        }
    })? {
        Plan::Accounted => Outcome::Accounted { record_id: ordinal },
        Plan::Linked { owner } => Outcome::Linked {
            record_id: ordinal,
            owner,
        },
        Plan::Deferred(reason) => Outcome::Deferred {
            record_id: ordinal,
            reason,
        },
        Plan::Generate(seed) => match inference
            .generate(index, &seed, &checkpoints.stages(ordinal))
            .instrument(tracing::info_span!("refine_record", record_id = ordinal))
            .await?
        {
            Generated::Deferred(reason) => Outcome::Deferred {
                record_id: ordinal,
                reason: DeferralReason::ModelDecision { note: reason },
            },
            Generated::AbbreviationScope => Outcome::Deferred {
                record_id: ordinal,
                reason: DeferralReason::GroupReview {
                    issue: ReconciliationIssue::AbbreviationScope,
                },
            },
            Generated::Proposed {
                proposal,
                tool_calls,
                tools,
            } => Outcome::Proposed {
                record_id: ordinal,
                proposal,
                tool_calls,
                tools,
            },
        },
    };
    Ok((outcome, false))
}

fn valid_research_metadata(calls: usize, tools: &[String]) -> bool {
    if calls == 0 {
        return tools.is_empty();
    }
    !tools.is_empty()
        && tools.len() <= calls
        && tools.iter().all(|tool| !tool.trim().is_empty())
        && tools.iter().collect::<BTreeSet<_>>().len() == tools.len()
}

#[cfg(test)]
mod tests {
    use super::valid_research_metadata;

    #[test]
    fn supplementary_research_is_optional_at_record_commit() {
        assert!(valid_research_metadata(0, &[]));
        assert!(valid_research_metadata(2, &["lookup_curated_entry".into()]));
        assert!(!valid_research_metadata(0, &["query_categories".into()]));
        assert!(!valid_research_metadata(1, &[]));
    }
}
