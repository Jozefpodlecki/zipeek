use super::super::{NativeRefinement, session::*, state::cancelled};
use super::Settlement;
use tokio::sync::watch;
use zipeek_db::refinement::*;
use zipeek_lexical_sources::LexicalSources;

pub async fn prepare(
    worker: &NativeRefinement,
    cancel: &mut watch::Receiver<bool>,
) -> Result<Option<LexicalSources>, RefinementError> {
    let sources = worker
        .0
        .sources
        .sources()
        .map_err(RefinementError::Invalid)?;
    if *cancel.borrow() {
        return Ok(None);
    }
    worker.event("index", "Preparing local Kaikki index");
    let indexing_sources = sources.clone();
    let index_task = worker
        .0
        .indexing_runtime
        .spawn(async move { indexing_sources.prepare_kaikki().await });
    tokio::select! {
        biased;
        _ = cancelled(cancel) => return Ok(None),
        result = index_task => match result {
            Ok(Ok(_)) => worker.event("index", "Kaikki index ready"),
            Ok(Err(error)) => worker.event("index_unavailable", error.to_string()),
            Err(error) => worker.event("index_unavailable", error.to_string()),
        }
    }
    Ok(Some(sources))
}

pub async fn settle(
    worker: &NativeRefinement,
    claim: &Claim,
    proposal: Proposal,
    latency_ms: u64,
) -> Result<Settlement, RefinementError> {
    let mut result = Settlement {
        outcome: JobOutcome::Completed,
        error: None,
        decision: None,
        committed: false,
    };
    match proposal.decision {
        Decision::Change { changes } => {
            worker.event(
                "persisting_refinement",
                "Validating and committing revision-checked change set",
            );
            match worker
                .0
                .database
                .commit_refinement(claim, changes, proposal.attribution, latency_ms)
                .await
            {
                Ok(_) => result.committed = true,
                Err(RefinementError::Invalid(message)) => {
                    result.outcome = JobOutcome::RetryScheduled;
                    result.error = Some(message);
                }
                Err(RefinementError::Protected) => {
                    result.outcome = JobOutcome::Deferred;
                    result.error = Some("Entry is protected".into());
                }
                Err(RefinementError::Conflict) => {
                    result.outcome = JobOutcome::Deferred;
                    result.error = Some("Entry revision changed during research; re-enqueue to research the current revision".into());
                }
                Err(error) => return Err(error),
            }
        }
        Decision::Unchanged { rationale } => {
            worker.event("unchanged", rationale.clone());
            result.decision = Some(RefinementDecision {
                outcome: RefinementOutcome::Unchanged,
                rationale,
                attribution: proposal.attribution,
            });
        }
        Decision::Defer { reason } => {
            result.outcome = JobOutcome::Deferred;
            result.error = Some(reason.clone());
            result.decision = Some(RefinementDecision {
                outcome: RefinementOutcome::Deferred,
                rationale: reason,
                attribution: proposal.attribution,
            });
        }
    }
    Ok(result)
}
