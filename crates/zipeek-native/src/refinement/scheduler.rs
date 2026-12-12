use super::{NativeRefinement, session};
use std::time::{Duration, Instant};
use tokio::sync::watch;
use zipeek_ai_client::{AiClient, AiClientError, AiFailureClass};
use zipeek_db::refinement::{JobOutcome, RefinementError, WorkerConfig, WorkerPhase};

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
    loop {
        if *cancel.borrow() {
            return Ok(());
        }
        worker.control().status.stage = Some("waiting_for_inference".into());
        let permit = tokio::select! {
            biased;
            _ = cancelled(&mut cancel) => return Ok(()),
            permit = worker.0.gate.background() => permit.map_err(|_| RefinementError::Unavailable)?,
        };
        worker.control().status.stage = Some("claiming".into());
        let claim = database.claim_refinement(3).await?;
        let Some(claim) = claim else {
            drop(permit);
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
        }
        worker.event("claimed", claim.target.clone());
        let mut completed = false;
        let outcome = if *cancel.borrow() {
            Ok((
                JobOutcome::Interrupted,
                Some("Stopped before research".into()),
            ))
        } else if claim.entry_id.is_none() {
            Ok((
                JobOutcome::Deferred,
                Some(
                    "Unresolved source record requires an entry-creation mutation contract".into(),
                ),
            ))
        } else {
            let result = tokio::select! {
                biased;
                _ = cancelled(&mut cancel) => Err(AiClientError::Cancelled),
                _ = worker.0.gate.foreground_requested() => Err(AiClientError::Cancelled),
                result = session::research(worker, &client, &config, &sources, &claim) => result,
            };
            match result {
                Ok(_proposal) if *cancel.borrow() => Ok((
                    JobOutcome::Interrupted,
                    Some("Stopped before commit".into()),
                )),
                Ok(proposal) => match proposal.decision {
                    session::Decision::Change { changes } => {
                        worker.event("validation", "Applying revision-checked change set");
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
                            Err(RefinementError::Protected | RefinementError::Conflict) => Ok((
                                JobOutcome::Deferred,
                                Some("Entry is protected or its revision changed".into()),
                            )),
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
                    let state = match error.class() {
                        AiFailureClass::Cancelled => JobOutcome::Interrupted,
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
                        error.to_string()
                    };
                    Ok((state, Some(detail)))
                }
            }
        };
        let (state, error) = outcome?;
        if !completed {
            worker.control().status.stage = Some("settling".into());
            database
                .finish_refinement(
                    &claim,
                    state,
                    error.clone(),
                    if matches!(state, JobOutcome::RetryScheduled) {
                        30_000
                    } else {
                        0
                    },
                    elapsed_ms(started),
                )
                .await?;
        }
        {
            let mut control = worker.control();
            match state {
                JobOutcome::Completed => {
                    control.status.completed += 1;
                    consecutive_failures = 0;
                }
                JobOutcome::Deferred => {
                    control.status.deferred += 1;
                    consecutive_failures = 0;
                }
                JobOutcome::RetryScheduled | JobOutcome::Failed => {
                    control.status.failed += 1;
                    consecutive_failures += 1;
                }
                JobOutcome::Interrupted | JobOutcome::Cancelled => {}
            }
            control.event(
                state.code(),
                error.clone().unwrap_or_else(|| claim.target.clone()),
            );
            control.status.target = None;
            control.status.headword = None;
        }
        drop(permit);
        if consecutive_failures >= FAILURE_LIMIT {
            return Err(RefinementError::Database(format!(
                "Refinement paused after {FAILURE_LIMIT} consecutive failures: {}",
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
