use super::{NativeRefinement, RunOptions, capability, state::*, tools::record_diagnostic_event};
use serde_json::json;
use std::time::{Duration, Instant};
use tokio::sync::watch;
use tracing::{info, warn};
use zipeek_ai_client::*;
use zipeek_ai_protocol::failure::HTTP_COMPLETION_DEADLINE;
use zipeek_db::refinement::*;

const POLL_INTERVAL: Duration = Duration::from_secs(2);
const FAILURE_LIMIT: u32 = 3;

struct CapabilityRun {
    status: CapabilityRunStatus,
    consecutive_failures: u32,
    last_failure_class: Option<String>,
    same_class_failures: u32,
}

impl CapabilityRun {
    fn new(capability: RefinementCapability) -> Self {
        Self {
            status: CapabilityRunStatus::new(capability),
            consecutive_failures: 0,
            last_failure_class: None,
            same_class_failures: 0,
        }
    }

    fn note_failure_class(&mut self, class: &str) {
        if self.last_failure_class.as_deref() == Some(class) {
            self.same_class_failures = self.same_class_failures.saturating_add(1);
        } else {
            self.same_class_failures = 1;
            self.last_failure_class = Some(class.to_owned());
        }
    }

    fn reset_streak(&mut self) {
        self.consecutive_failures = 0;
        self.same_class_failures = 0;
        self.last_failure_class = None;
    }

    fn settle(&mut self, outcome: JobOutcome) {
        match outcome {
            JobOutcome::Completed => {
                self.status.completed = self.status.completed.saturating_add(1);
                self.reset_streak();
            }
            JobOutcome::Deferred => {
                self.status.deferred = self.status.deferred.saturating_add(1);
                self.reset_streak();
            }
            JobOutcome::RetryScheduled | JobOutcome::Failed => {
                self.status.failed = self.status.failed.saturating_add(1);
                self.consecutive_failures = self.consecutive_failures.saturating_add(1);
            }
            JobOutcome::Interrupted | JobOutcome::Cancelled | JobOutcome::Blocked => {}
        }
    }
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
    let Some(resources) = capability::prepare(worker, &config, &mut cancel).await? else {
        return Ok(());
    };
    {
        let mut control = worker.control();
        if control.status.phase == WorkerPhase::Stopping {
            return Ok(());
        }
        control.status.phase = WorkerPhase::Running;
        control.event("running", "Initialization complete".into());
    }
    let mut runs: Vec<_> = config
        .enabled_capabilities
        .iter()
        .copied()
        .map(CapabilityRun::new)
        .collect();
    let mut next_capability = 0;
    let mut processed = 0_u32;
    loop {
        if options.limit.is_some_and(|limit| processed >= limit) {
            return Ok(());
        }
        if *cancel.borrow() {
            return Ok(());
        }
        worker
            .control()
            .set_execution_phase("waiting_for_inference");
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
        worker.control().set_execution_phase("claiming");
        let claim_started = Instant::now();
        let mut selected = None;
        for offset in 0..runs.len() {
            if *cancel.borrow() {
                return Ok(());
            }
            let index = (next_capability + offset) % runs.len();
            let run = &runs[index];
            if run.status.paused_reason.is_some() {
                continue;
            }
            let capability = run.status.capability;
            let claim = match options.entry_id {
                Some(id) => database.claim_refinement_entry(capability, 3, id).await?,
                None => database.claim_refinement(capability, 3).await?,
            };
            if let Some(claim) = claim {
                if claim.capability != capability {
                    return Err(RefinementError::Invalid(
                        "Claim capability does not match selected capability".into(),
                    ));
                }
                next_capability = (index + 1) % runs.len();
                selected = Some((index, claim));
                break;
            }
        }
        info!(
            elapsed_ms = elapsed_ms(claim_started),
            event = "refinement_claim_timing"
        );
        let Some((run_index, claim)) = selected else {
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
            control.status.capability = Some(claim.capability);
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
        let mut decision = None;
        let outcome: Result<(JobOutcome, Option<String>), RefinementError> = if *cancel.borrow() {
            Ok((
                JobOutcome::Interrupted,
                Some("Stopped before research".into()),
            ))
        } else {
            let result = tokio::select! {
                biased;
                _ = cancelled(&mut cancel) => Err(AiClientError::Cancelled),
                _ = worker.0.gate.foreground_requested() => Err(AiClientError::Cancelled),
                result = capability::research(worker, &client, &config, &resources, &claim, &options) => result,
            };
            match result {
                Ok(_proposal) if *cancel.borrow() => Ok((
                    JobOutcome::Interrupted,
                    Some("Stopped before commit".into()),
                )),
                Ok(proposal) => {
                    let settlement =
                        capability::settle(worker, &claim, proposal, elapsed_ms(started)).await?;
                    completed = settlement.committed;
                    decision = settlement.decision;
                    Ok((settlement.outcome, settlement.error))
                }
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
                            AiFailureClass::TransportTimeout => format!(
                                "AI transport timeout (request budget {}s; session budget {}s; elapsed {}ms; attempt {}): {error}",
                                HTTP_COMPLETION_DEADLINE.as_secs(),
                                config.deadline_seconds,
                                elapsed_ms(started),
                                claim.attempt
                            ),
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
        let (mut state, error) = outcome?;
        let (stage, tool_calls, attempt_tool_calls) = {
            let mut control = worker.control();
            control.status.execution_started_at_ms = None;
            (
                control.status.execution_phase.clone(),
                control.status.tool_calls,
                control.status.attempt_tool_calls,
            )
        };
        if matches!(state, JobOutcome::RetryScheduled | JobOutcome::Failed) {
            let class = failure_class.map_or_else(
                || "mutation_validation".to_owned(),
                |class| format!("{class:?}"),
            );
            runs[run_index].note_failure_class(&class);
            warn!(target_id = %claim.target, attempt = claim.attempt, revision = claim.revision,
                failure_class = %class, stage = ?stage, elapsed_ms = elapsed_ms(started), deadline_seconds = config.deadline_seconds,
                event = "job_failed");
            record_diagnostic_event(
                worker,
                &claim,
                "failure_context",
                json!({
                    "class": class, "stage": stage, "capability": claim.capability, "elapsed_ms": elapsed_ms(started),
                    "deadline_seconds": config.deadline_seconds, "tool_calls_this_run": tool_calls,
                    "tool_calls_this_attempt": attempt_tool_calls,
                    "expected_revision": claim.revision, "attempt": claim.attempt
                }),
            )
            .await;
        }
        if !completed {
            worker.control().set_execution_phase("settling");
            state = database
                .finish_refinement(
                    &claim,
                    state,
                    decision,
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
        let global_rejection = matches!(
            failure_class,
            Some(AiFailureClass::AuthenticationRequired | AiFailureClass::RequestRejected)
        );
        let pause_reason = {
            let run = &mut runs[run_index];
            run.settle(state);
            if !global_rejection && run.consecutive_failures >= FAILURE_LIMIT {
                let reason = format!(
                    "{} paused after {FAILURE_LIMIT} consecutive failures. Last target: {} (attempt {}, class {}, same-class streak {}). {}",
                    run.status.capability.label(),
                    claim.target,
                    claim.attempt,
                    run.last_failure_class.as_deref().unwrap_or("unknown"),
                    run.same_class_failures,
                    error.as_deref().unwrap_or_default(),
                );
                run.status.paused_reason = Some(reason.clone());
                Some(reason)
            } else {
                None
            }
        };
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
            control.status.completed = runs.iter().map(|run| run.status.completed).sum();
            control.status.deferred = runs.iter().map(|run| run.status.deferred).sum();
            control.status.failed = runs.iter().map(|run| run.status.failed).sum();
            control.status.capability_runs = runs.iter().map(|run| run.status.clone()).collect();
            control.event(
                state.code(),
                error.clone().unwrap_or_else(|| claim.target.clone()),
            );
            if let Some(reason) = &pause_reason {
                control.event("capability_paused", reason.clone());
            }
            control.status.capability = None;
            control.status.target = None;
            control.status.headword = None;
            control.status.attempt = None;
            control.status.attempt_started_at_ms = None;
            control.status.attempt_tool_calls = 0;
        }
        drop(permit);
        processed = processed.saturating_add(1);
        if global_rejection {
            return Err(RefinementError::WorkerPaused(format!(
                "Provider rejected the request for {} (attempt {}): {}. Review AI endpoint, credentials or request configuration before restarting.",
                claim.target,
                claim.attempt,
                error.unwrap_or_default()
            )));
        }
        if let Some(reason) = pause_reason {
            if runs.iter().all(|run| run.status.paused_reason.is_some()) {
                return Err(RefinementError::WorkerPaused(reason));
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failures_and_successes_are_accounted_per_capability() {
        let mut lexical = CapabilityRun::new(RefinementCapability::Lexical);
        let mut visual = CapabilityRun::new(RefinementCapability::VisualRepresentation);
        for _ in 0..FAILURE_LIMIT {
            visual.note_failure_class("validation");
            visual.settle(JobOutcome::RetryScheduled);
            lexical.settle(JobOutcome::Completed);
        }
        assert_eq!(visual.consecutive_failures, FAILURE_LIMIT);
        assert_eq!(visual.same_class_failures, FAILURE_LIMIT);
        assert_eq!(visual.status.failed, u64::from(FAILURE_LIMIT));
        assert_eq!(lexical.consecutive_failures, 0);
        assert_eq!(lexical.status.completed, u64::from(FAILURE_LIMIT));
        visual.settle(JobOutcome::Interrupted);
        assert_eq!(visual.consecutive_failures, FAILURE_LIMIT);
        visual.settle(JobOutcome::Deferred);
        assert_eq!(visual.consecutive_failures, 0);
        assert_eq!(visual.status.deferred, 1);
        assert_eq!(lexical.status.failed, 0);
    }
}
