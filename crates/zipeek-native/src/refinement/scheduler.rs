use super::{NativeRefinement, RunOptions, session, state::now_ms, tools::record_diagnostic_event};
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{info, warn};
use zipeek_ai_client::{AiClient, AiClientError, AiFailureClass};
use zipeek_db::refinement::{
    AttemptTiming, JobOutcome, RefinementError, SOURCE_MUTATION_BLOCKED_REASON, WorkerConfig,
    WorkerPhase,
};

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const FAILURE_LIMIT: u32 = 3;

pub async fn cancelled(receiver: &mut watch::Receiver<bool>) {
    if *receiver.borrow() {
        return;
    }
    let _ = receiver.wait_for(|value| *value).await;
}

pub async fn run(
    worker: &NativeRefinement,
    config: WorkerConfig,
    options: RunOptions,
    mut cancel: watch::Receiver<bool>,
) -> Result<(), RefinementError> {
    let database = &worker.0.database;
    worker.event("initializing", "Preparing persistent refinement queue");
    database.initialize_refinement().await?;
    let client = AiClient::new(&config.endpoint, &config.model)
        .map_err(|error| RefinementError::Invalid(error.to_string()))?;
    let sources = worker
        .0
        .sources
        .sources()
        .map_err(RefinementError::Invalid)?;
    if *cancel.borrow() {
        return Ok(());
    }
    worker.event("index", "Preparing local Kaikki index");
    let indexing_sources = sources.clone();
    let index_task = worker
        .0
        .indexing_runtime
        .spawn(async move { indexing_sources.prepare_kaikki().await });
    tokio::select! {
        biased;
        _ = cancelled(&mut cancel) => return Ok(()),
        result = index_task => match result {
            Ok(Ok(_)) => worker.event("index", "Kaikki index ready"),
            Ok(Err(error)) => worker.event("index_unavailable", error.to_string()),
            Err(error) => worker.event("index_unavailable", error.to_string()),
        }
    }
    {
        let mut control = worker.control();
        if control.status.phase == WorkerPhase::Stopping {
            return Ok(());
        }
        control.status.phase = WorkerPhase::Running;
        control.event("running", "Initialization complete".into());
    }
    let mut consecutive_failures = 0;
    let mut last_failure_class = None::<String>;
    let mut same_class_failures = 0_u32;
    let mut processed = 0_u32;
    loop {
        if options.limit.is_some_and(|limit| processed >= limit) {
            return Ok(());
        }
        if *cancel.borrow() {
            return Ok(());
        }
        worker.control().status.stage = Some("waiting_for_inference".into());
        let gate_started = Instant::now();
        let permit = tokio::select! {
            biased;
            _ = cancelled(&mut cancel) => return Ok(()),
            permit = worker.0.gate.background() => permit.map_err(|_| RefinementError::Unavailable)?,
        };
        info!(
            elapsed_ms = elapsed_ms(gate_started),
            event = "refinement_capacity_wait"
        );
        worker.control().status.stage = Some("claiming".into());
        let claim_started = Instant::now();
        let claim = match options.entry_id {
            Some(id) => database.claim_refinement_entry(3, id).await?,
            None => database.claim_refinement(3).await?,
        };
        info!(
            elapsed_ms = elapsed_ms(claim_started),
            event = "refinement_claim_timing"
        );
        let Some(claim) = claim else {
            drop(permit);
            if options.limit.is_some() {
                return Ok(());
            }
            worker.event("idle", "No eligible job currently ready");
            tokio::select! {
                _ = cancelled(&mut cancel) => return Ok(()),
                _ = tokio::time::sleep(POLL_INTERVAL) => {},
            }
            continue;
        };
        let started = Instant::now();
        {
            let mut control = worker.control();
            control.status.target = Some(claim.target.clone());
            control.status.headword = None;
            control.status.attempt = Some(claim.attempt);
            control.status.attempt_started_at_ms = Some(now_ms());
            control.status.attempt_tool_calls = 0;
        }
        worker.event("claimed", claim.target.clone());
        info!(target_id = %claim.target, attempt = claim.attempt, revision = claim.revision, event = "job_claimed");
        let mut failure_class = None;
        let mut completed = false;
        let outcome = if *cancel.borrow() {
            Ok((
                JobOutcome::Interrupted,
                Some("Stopped before research".into()),
            ))
        } else if claim.entry_id.is_none() {
            Ok((
                JobOutcome::Blocked,
                Some(SOURCE_MUTATION_BLOCKED_REASON.into()),
            ))
        } else {
            let result = tokio::select! {
                biased;
                _ = cancelled(&mut cancel) => Err(AiClientError::Cancelled),
                _ = worker.0.gate.foreground_requested() => Err(AiClientError::Cancelled),
                result = session::research(worker, &client, &config, &sources, &claim, &options) => result,
            };
            match result {
                Ok(_proposal) if *cancel.borrow() => Ok((
                    JobOutcome::Interrupted,
                    Some("Stopped before commit".into()),
                )),
                Ok(proposal) => match proposal.decision {
                    session::Decision::Change { changes } => {
                        worker.event(
                            "persisting_refinement",
                            "Validating and committing revision-checked change set",
                        );
                        let latency_ms = elapsed_ms(started);
                        match database
                            .commit_refinement(&claim, changes, proposal.attribution, latency_ms)
                            .await
                        {
                            Ok(_) => {
                                completed = true;
                                Ok((JobOutcome::Completed, None))
                            }
                            Err(RefinementError::Invalid(message)) => {
                                Ok((JobOutcome::RetryScheduled, Some(message)))
                            }
                            Err(RefinementError::Protected) => Ok((JobOutcome::Deferred, Some("Entry is protected".into()))),
                            Err(RefinementError::Conflict) => Ok((JobOutcome::Deferred, Some("Entry revision changed during research; re-enqueue to research the current revision".into()))),
                            Err(error) => Err(error),
                        }
                    }
                    session::Decision::Unchanged { rationale } => {
                        worker.event("unchanged", rationale.clone());
                        database
                            .record_refinement_event(&claim, "unchanged", rationale)
                            .await?;
                        Ok((JobOutcome::Completed, None))
                    }
                    session::Decision::Defer { reason } => Ok((JobOutcome::Deferred, Some(reason))),
                },
                Err(error) => {
                    failure_class = Some(error.class());
                    let state = match error.class() {
                        AiFailureClass::Cancelled => JobOutcome::Interrupted,
                        AiFailureClass::AuthenticationRequired
                        | AiFailureClass::RequestRejected => JobOutcome::RetryScheduled,
                        AiFailureClass::ContextBudget | AiFailureClass::OutputLimit => {
                            JobOutcome::Deferred
                        }
                        _ => JobOutcome::RetryScheduled,
                    };
                    let detail = if matches!(state, JobOutcome::Interrupted) {
                        if *cancel.borrow() {
                            "Worker stop requested".into()
                        } else {
                            "Yielded to foreground inference".into()
                        }
                    } else {
                        match error.class() {
                            AiFailureClass::Deadline => format!(
                                "AI deadline exceeded (session budget {}s; elapsed {}ms; attempt {}): {error}",
                                config.deadline_seconds,
                                elapsed_ms(started),
                                claim.attempt
                            ),
                            class => format!("AI {class:?} (attempt {}): {error}", claim.attempt),
                        }
                    };
                    Ok((state, Some(detail)))
                }
            }
        };
        let (state, error) = outcome?;
        let (stage, tool_calls, attempt_tool_calls) = {
            let mut control = worker.control();
            control.status.execution_started_at_ms = None;
            (
                control.status.stage.clone(),
                control.status.tool_calls,
                control.status.attempt_tool_calls,
            )
        };
        if matches!(state, JobOutcome::RetryScheduled | JobOutcome::Failed) {
            let class = failure_class.map_or_else(
                || "mutation_validation".to_owned(),
                |class| format!("{class:?}"),
            );
            if last_failure_class.as_ref() == Some(&class) {
                same_class_failures += 1;
            } else {
                same_class_failures = 1;
                last_failure_class = Some(class.clone());
            }
            warn!(target_id = %claim.target, attempt = claim.attempt, revision = claim.revision,
                failure_class = %class, stage = ?stage, elapsed_ms = elapsed_ms(started), deadline_seconds = config.deadline_seconds,
                event = "job_failed");
            record_diagnostic_event(
                worker,
                &claim,
                "failure_context",
                json!({
                    "class": class, "stage": stage, "elapsed_ms": elapsed_ms(started),
                    "deadline_seconds": config.deadline_seconds, "tool_calls_this_run": tool_calls,
                    "tool_calls_this_attempt": attempt_tool_calls,
                    "expected_revision": claim.revision, "attempt": claim.attempt
                }),
            )
            .await;
        }
        if !completed {
            worker.control().status.stage = Some("settling".into());
            database
                .finish_refinement(
                    &claim,
                    state,
                    error.clone(),
                    if matches!(state, JobOutcome::RetryScheduled) {
                        match failure_class {
                            Some(AiFailureClass::Busy | AiFailureClass::Unavailable) => 60_000,
                            Some(
                                AiFailureClass::AuthenticationRequired
                                | AiFailureClass::RequestRejected,
                            ) => 300_000,
                            _ => 30_000,
                        }
                    } else {
                        0
                    },
                    elapsed_ms(started),
                )
                .await?;
        }
        info!(target_id = %claim.target, attempt = claim.attempt, outcome = state.code(), elapsed_ms = elapsed_ms(started), event = "job_settled");
        {
            let mut control = worker.control();
            control.status.attempt_timings.push(AttemptTiming {
                target: claim.target.clone(),
                outcome: state.code().into(),
                elapsed_ms: elapsed_ms(started),
            });
            if control.status.attempt_timings.len() > 128 {
                control.status.attempt_timings.remove(0);
            }
            match state {
                JobOutcome::Completed => {
                    control.status.completed += 1;
                    consecutive_failures = 0;
                    same_class_failures = 0;
                    last_failure_class = None;
                }
                JobOutcome::Deferred => {
                    control.status.deferred += 1;
                    consecutive_failures = 0;
                    same_class_failures = 0;
                    last_failure_class = None;
                }
                JobOutcome::RetryScheduled | JobOutcome::Failed => {
                    control.status.failed += 1;
                    consecutive_failures += 1;
                }
                JobOutcome::Interrupted | JobOutcome::Cancelled | JobOutcome::Blocked => {}
            }
            control.event(
                state.code(),
                error.clone().unwrap_or_else(|| claim.target.clone()),
            );
            control.status.target = None;
            control.status.headword = None;
            control.status.attempt = None;
            control.status.attempt_started_at_ms = None;
            control.status.attempt_tool_calls = 0;
        }
        drop(permit);
        processed = processed.saturating_add(1);
        if matches!(
            failure_class,
            Some(AiFailureClass::AuthenticationRequired | AiFailureClass::RequestRejected)
        ) {
            return Err(RefinementError::WorkerPaused(format!(
                "Provider rejected the request for {} (attempt {}): {}. Review AI endpoint, credentials or request configuration before restarting.",
                claim.target,
                claim.attempt,
                error.unwrap_or_default()
            )));
        }
        if consecutive_failures >= FAILURE_LIMIT {
            return Err(RefinementError::WorkerPaused(format!(
                "Refinement paused after {FAILURE_LIMIT} consecutive failures. Last target: {} (attempt {}, class {}, same-class streak {}). {}",
                claim.target,
                claim.attempt,
                last_failure_class.as_deref().unwrap_or("unknown"),
                same_class_failures,
                error.unwrap_or_default()
            )));
        }
        if *cancel.borrow() {
            return Ok(());
        }
        tokio::task::yield_now().await;
    }
}

fn elapsed_ms(started: Instant) -> u64 {
    started.elapsed().as_millis().min(u64::MAX as u128) as u64
}
