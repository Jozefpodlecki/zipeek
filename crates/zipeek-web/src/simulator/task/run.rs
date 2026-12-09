use crate::platform::storage::StorageGeneration;
use crate::simulator::engine::encode_study_sets;
use std::rc::Rc;

use chrono::{DateTime, Utc};
use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use zipeek_services::database::DatabaseService;

use crate::courses::MaterialRepository;
use crate::simulator::SimulatorRepository;
use crate::simulator::engine::AdvanceOptions;
use crate::simulator::engine::CancellationToken;
use crate::simulator::engine::RecordingSummary;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioBuilder;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::engine::SimulatorCatalogue;
use crate::simulator::engine::{EventPersistenceError, prepare_event};
use crate::statistics::LearningHistoryRepository;
use zipeek_db::learning::simulation::IMPORT_BATCH_EVENTS;

use super::{
    RecordingBatchKind, ResponsivenessOperation, RunMode, SimulatorStage, SimulatorTaskController,
    StoragePhase, error::SimulatorTaskError,
};

const GENERATION_PROGRESS: usize = 35;
const RECORDING_PROGRESS: usize = 64;

pub async fn execute(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    mode: RunMode,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    queries: &SimulatorRepository,
    courses: &MaterialRepository,
    generation: Option<&StorageGeneration>,
) -> Result<Option<RecordingSummary>, SimulatorTaskError> {
    cancellation.ensure_not_cancelled()?;
    ensure_generation(generation)?;
    controller.publish(
        0,
        SimulatorStage::Preflight,
        "Loading catalogue identities".to_owned(),
    );
    yield_to_browser().await;
    cancellation.ensure_not_cancelled()?;
    let catalogue = SimulatorCatalogue::load(queries, courses, &configuration).await?;
    cancellation.ensure_not_cancelled()?;
    let generation_progress = if mode == RunMode::Preview {
        99
    } else {
        GENERATION_PROGRESS
    };
    let scenario = generate(
        configuration,
        end_at,
        generation_progress,
        cancellation,
        controller,
    )
    .await?;
    controller.generated(scenario.clone());
    cancellation.ensure_not_cancelled()?;
    if mode == RunMode::Preview {
        return Ok(None);
    }
    if scenario.sessions.len() <= scenario.game_visits {
        return Err(SimulatorTaskError::NoPracticeRecords);
    }
    let sets = controller
        .measure(ResponsivenessOperation::StudySetEncoding, || {
            encode_study_sets(configuration.seed, &scenario.earliest, &catalogue)
        })
        .map_err(SimulatorTaskError::EncodeStudySets)?;
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        GENERATION_PROGRESS,
        SimulatorStage::Replacing,
        "Clearing previous learning history".to_owned(),
    );
    ensure_generation(generation)?;
    controller.storage(StoragePhase::Replacing);
    LearningHistoryRepository::new(database.clone())
        .erase()
        .await
        .map_err(SimulatorTaskError::ReplaceHistory)?;
    controller.storage(StoragePhase::Recording);
    cancellation.ensure_not_cancelled()?;
    let summary = record(
        &scenario,
        &catalogue,
        &sets,
        configuration.seed,
        cancellation,
        controller,
        database,
        generation,
    )
    .await?;
    cancellation.ensure_not_cancelled()?;
    ensure_generation(generation)?;
    Ok(Some(summary))
}

async fn generate(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    generation_progress: usize,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
) -> Result<Rc<Scenario>, SimulatorTaskError> {
    controller.publish(
        0,
        SimulatorStage::Generating,
        "Generating scenario".to_owned(),
    );
    let mut builder = controller.measure(ResponsivenessOperation::ScenarioSetup, || {
        ScenarioBuilder::new(configuration, end_at)
    })?;
    let mut reported = 0;
    loop {
        cancellation.ensure_not_cancelled()?;
        let report = controller.measure(ResponsivenessOperation::GenerationStep, || {
            builder.advance(cancellation, AdvanceOptions::default())
        })?;
        let percentage = report
            .percentage(generation_progress)
            .min(generation_progress);
        if percentage != reported {
            reported = percentage;
            controller.publish(
                percentage,
                SimulatorStage::Generating,
                format!("{} of {} batches", report.completed_work, report.total_work),
            );
        }
        yield_to_browser().await;
        if report.finished {
            break;
        }
    }
    cancellation.ensure_not_cancelled()?;
    let scenario = Rc::new(
        controller.measure(ResponsivenessOperation::ScenarioFinalization, || {
            builder.finish()
        })?,
    );
    cancellation.ensure_not_cancelled()?;
    Ok(scenario)
}

async fn record(
    scenario: &Scenario,
    catalogue: &SimulatorCatalogue,
    sets: &[zipeek_db::contracts::HistoryRow],
    seed: u64,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    generation: Option<&StorageGeneration>,
) -> Result<RecordingSummary, SimulatorTaskError> {
    controller.publish(
        GENERATION_PROGRESS,
        SimulatorStage::Recording,
        "Writing simulated events".to_owned(),
    );
    let total_events = scenario.sessions.len().max(1);
    let mut summary = RecordingSummary::default();
    for batch in sets.chunks(IMPORT_BATCH_EVENTS) {
        cancellation.ensure_not_cancelled()?;
        ensure_generation(generation)?;
        controller.batch_started(RecordingBatchKind::StudySets);
        database
            .import_simulation_batch(
                batch.to_vec(),
                controller.batch_progress(),
                controller.worker_diagnostics(),
            )
            .await
            .map_err(|source| SimulatorTaskError::SaveStudySet {
                id: batch[0].session_id.clone(),
                source: source.into(),
            })?;
        summary.study_set_records += batch.len();
        controller.recorded(summary);
        yield_to_browser().await;
    }
    let mut rows = Vec::with_capacity(IMPORT_BATCH_EVENTS);
    let mut pending_summary = summary;
    let mut completed = 0;
    for event in scenario.events() {
        cancellation.ensure_not_cancelled()?;
        completed = event.sequence.index() + 1;
        let (event_rows, outcome) = controller
            .measure(ResponsivenessOperation::EventPreparation, || {
                prepare_event(seed, event, catalogue)
            })?;
        rows.extend(event_rows);
        pending_summary.observe(outcome);
        if rows.len() >= IMPORT_BATCH_EVENTS || completed == total_events {
            ensure_generation(generation)?;
            controller.batch_started(RecordingBatchKind::LearningEvents);
            database
                .import_simulation_batch(
                    std::mem::replace(&mut rows, Vec::with_capacity(IMPORT_BATCH_EVENTS)),
                    controller.batch_progress(),
                    controller.worker_diagnostics(),
                )
                .await
                .map_err(|source| EventPersistenceError::Storage {
                    sequence: completed,
                    source: source.into(),
                })?;
            summary = pending_summary;
            controller.recorded(summary);
            let percentage = GENERATION_PROGRESS + completed * RECORDING_PROGRESS / total_events;
            controller.publish(
                percentage,
                SimulatorStage::Recording,
                format!("{completed} of {total_events} events"),
            );
            yield_to_browser().await;
        }
    }
    if !rows.is_empty() {
        cancellation.ensure_not_cancelled()?;
        ensure_generation(generation)?;
        controller.batch_started(RecordingBatchKind::LearningEvents);
        database
            .import_simulation_batch(
                rows,
                controller.batch_progress(),
                controller.worker_diagnostics(),
            )
            .await
            .map_err(|source| EventPersistenceError::Storage {
                sequence: completed,
                source: source.into(),
            })?;
        summary = pending_summary;
    }
    controller.recorded(summary);
    if summary.practice_records == 0 {
        return Err(SimulatorTaskError::NoPracticeRecords);
    }
    if summary.game_records != scenario.game_visits
        || summary.practice_records != scenario.sessions.len() - scenario.game_visits
        || summary.study_set_records != sets.len()
    {
        return Err(SimulatorTaskError::RecordCountMismatch);
    }
    Ok(summary)
}

pub async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}

fn ensure_generation(generation: Option<&StorageGeneration>) -> Result<(), SimulatorTaskError> {
    if let Some(generation) = generation {
        generation.ensure_current()?;
    }
    Ok(())
}
