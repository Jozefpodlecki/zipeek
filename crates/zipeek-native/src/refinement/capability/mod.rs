mod difficulty;
mod lexical;
mod visual;

use super::{NativeRefinement, RunOptions, session};
use tokio::sync::watch;
use zipeek_ai_client::*;
use zipeek_db::refinement::*;
use zipeek_lexical_sources::LexicalSources;

pub struct PreparedCapabilities {
    lexical_sources: Option<LexicalSources>,
}

pub async fn prepare(
    worker: &NativeRefinement,
    config: &WorkerConfig,
    cancel: &mut watch::Receiver<bool>,
) -> Result<Option<PreparedCapabilities>, RefinementError> {
    if *cancel.borrow() {
        return Ok(None);
    }
    let lexical_sources = if config
        .enabled_capabilities
        .contains(&RefinementCapability::Lexical)
    {
        let Some(sources) = lexical::prepare(worker, cancel).await? else {
            return Ok(None);
        };
        Some(sources)
    } else {
        None
    };
    if config
        .enabled_capabilities
        .contains(&RefinementCapability::Difficulty)
    {
        worker.event("initializing", "Reconciling vocabulary difficulty jobs");
        worker.0.database.prepare_difficulty_refinement().await?;
        if *cancel.borrow() {
            return Ok(None);
        }
    }
    if config
        .enabled_capabilities
        .contains(&RefinementCapability::VisualRepresentation)
    {
        worker.event(
            "initializing",
            "Reconciling missing and stale sense visual assessments",
        );
        worker.0.database.prepare_visual_refinement().await?;
        if *cancel.borrow() {
            return Ok(None);
        }
    }
    Ok(Some(PreparedCapabilities { lexical_sources }))
}

pub enum Proposal {
    Lexical(session::Proposal),
    Difficulty(difficulty::Proposal),
    Visual(visual::Proposal),
}

pub struct Settlement {
    pub outcome: JobOutcome,
    pub error: Option<String>,
    pub decision: Option<RefinementDecision>,
    pub committed: bool,
}

pub async fn research(
    worker: &NativeRefinement,
    client: &AiClient,
    config: &WorkerConfig,
    resources: &PreparedCapabilities,
    claim: &Claim,
    options: &RunOptions,
) -> Result<Proposal, AiClientError> {
    match claim.capability {
        RefinementCapability::Lexical => {
            let sources = resources.lexical_sources.as_ref().ok_or_else(|| {
                AiClientError::Message("Lexical capability resources are unavailable".into())
            })?;
            session::research(worker, client, config, sources, claim, options)
                .await
                .map(Proposal::Lexical)
        }
        RefinementCapability::Difficulty => {
            difficulty::research(worker, client, config, claim, options)
                .await
                .map(Proposal::Difficulty)
        }
        RefinementCapability::VisualRepresentation => {
            visual::research(worker, client, config, claim, options)
                .await
                .map(Proposal::Visual)
        }
        _ => Err(AiClientError::Message(
            "Refinement capability has no execution contract".into(),
        )),
    }
}

pub async fn settle(
    worker: &NativeRefinement,
    claim: &Claim,
    proposal: Proposal,
    latency_ms: u64,
) -> Result<Settlement, RefinementError> {
    match (claim.capability, proposal) {
        (RefinementCapability::Lexical, Proposal::Lexical(proposal)) => {
            lexical::settle(worker, claim, proposal, latency_ms).await
        }
        (RefinementCapability::Difficulty, Proposal::Difficulty(proposal)) => {
            difficulty::settle(worker, claim, proposal, latency_ms).await
        }
        (RefinementCapability::VisualRepresentation, Proposal::Visual(proposal)) => {
            visual::settle(worker, claim, proposal, latency_ms).await
        }
        _ => Err(RefinementError::Invalid(
            "Proposal capability does not match claim".into(),
        )),
    }
}
