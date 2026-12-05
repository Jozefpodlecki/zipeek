use crate::simulator::engine::encode_study_sets;
use std::rc::Rc;

use chrono::{DateTime, Utc};
use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use zipeek_services::database::DatabaseService;

use crate::courses::CourseRepository;
use crate::simulator::SimulatorRepository;
use crate::simulator::engine::AdvanceOptions;
use crate::simulator::engine::CancellationToken;
use crate::simulator::engine::RecordingAudit;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioBuilder;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::engine::SimulatorCatalogue;
use crate::simulator::engine::{EventPersistenceError, prepare_event};
use crate::statistics::LearningHistoryRepository;
use zipeek_db::learning::simulation::IMPORT_BATCH_EVENTS;

use super::{
    SimulatorStage, SimulatorTaskController, StoragePhase, error::SimulatorTaskError, verification,
};

const GENERATION_PROGRESS: usize = 35;
const RECORDING_PROGRESS: usize = 60;

pub async fn execute(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    queries: &SimulatorRepository,
    courses: &CourseRepository,
) -> Result<(Rc<Scenario>, RecordingAudit), SimulatorTaskError> {
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        0,
        SimulatorStage::Preflight,
        "Loading catalogue identities".to_owned(),
    );
    yield_to_browser().await;
    cancellation.ensure_not_cancelled()?;
    let catalogue = SimulatorCatalogue::load(queries, courses, &configuration).await?;
    cancellation.ensure_not_cancelled()?;
    let scenario = generate(configuration, end_at, cancellation, controller).await?;
    controller.generated(scenario.clone());
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        GENERATION_PROGRESS,
        SimulatorStage::Replacing,
        "Clearing previous learning history".to_owned(),
    );
    controller.storage(StoragePhase::Replacing);
    LearningHistoryRepository::new(database.clone())
        .erase()
        .await
        .map_err(SimulatorTaskError::ReplaceHistory)?;
    controller.storage(StoragePhase::Recording);
    cancellation.ensure_not_cancelled()?;
    let mut audit = record(
        &scenario,
        &catalogue,
        configuration.seed,
        cancellation,
        controller,
        database,
    )
    .await?;
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        95,
        SimulatorStage::Verifying,
        "Reading saved Practice evidence".to_owned(),
    );
    let verified = verification::verify(
        &scenario,
        &catalogue,
        configuration.seed,
        cancellation,
        controller,
        database,
    )
    .await?;
    if verified.events != audit.practice_records + audit.game_records + audit.study_set_records {
        return Err(verification::RecordingVerificationError::CountMismatch {
            entity: zipeek_db::learning::queries::AuditEntity::Events,
            expected: audit.practice_records + audit.game_records + audit.study_set_records,
            actual: verified.events,
        }
        .into());
    }
    audit.verified_practice_records = audit.practice_records;
    audit.verified_game_records = verified.games;
    audit.verified_study_set_records = verified.sets;
    audit.observation_records = verified.observations;
    audit.verified_observation_records = verified.observations;
    audit.projection_records = verified.projections;
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        100,
        SimulatorStage::Complete,
        "Stored Practice evidence verified".to_owned(),
    );
    Ok((scenario, audit))
}

async fn generate(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
) -> Result<Rc<Scenario>, SimulatorTaskError> {
    controller.publish(
        0,
        SimulatorStage::Generating,
        "Generating scenario".to_owned(),
    );
    let mut builder = ScenarioBuilder::new(configuration, end_at)?;
    let mut reported = 0;
    loop {
        cancellation.ensure_not_cancelled()?;
        let report = builder.advance(cancellation, AdvanceOptions::default())?;
        let percentage = report
            .percentage(GENERATION_PROGRESS)
            .min(GENERATION_PROGRESS);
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
    let scenario = Rc::new(builder.finish()?);
    cancellation.ensure_not_cancelled()?;
    Ok(scenario)
}

async fn record(
    scenario: &Scenario,
    catalogue: &SimulatorCatalogue,
    seed: u64,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
) -> Result<RecordingAudit, SimulatorTaskError> {
    controller.publish(
        GENERATION_PROGRESS,
        SimulatorStage::Recording,
        "Writing simulated events".to_owned(),
    );
    let total_events = scenario.sessions.len().max(1);
    let mut reported = GENERATION_PROGRESS;
    let mut audit = RecordingAudit::default();
    let sets = encode_study_sets(seed, &scenario.earliest, catalogue)
        .map_err(SimulatorTaskError::EncodeStudySets)?;
    for batch in sets.chunks(IMPORT_BATCH_EVENTS) {
        cancellation.ensure_not_cancelled()?;
        database
            .import_simulation_batch(batch.to_vec())
            .await
            .map_err(|source| SimulatorTaskError::SaveStudySet {
                id: batch[0].session_id.clone(),
                source: source.into(),
            })?;
        audit.study_set_records += batch.len();
        controller.recorded(audit);
        yield_to_browser().await;
    }
    let mut rows = Vec::with_capacity(IMPORT_BATCH_EVENTS);
    let mut pending_audit = audit;
    let mut completed = 0;
    for event in scenario.events() {
        cancellation.ensure_not_cancelled()?;
        completed = event.sequence.index() + 1;
        let (event_rows, outcome) = prepare_event(seed, event, catalogue)?;
        rows.extend(event_rows);
        pending_audit.observe(outcome);
        if rows.len() >= IMPORT_BATCH_EVENTS || completed == total_events {
            database
                .import_simulation_batch(std::mem::take(&mut rows))
                .await
                .map_err(|source| EventPersistenceError::Storage {
                    sequence: completed,
                    source: source.into(),
                })?;
            audit = pending_audit;
            controller.recorded(audit);
            let percentage = GENERATION_PROGRESS + completed * RECORDING_PROGRESS / total_events;
            if percentage != reported {
                reported = percentage;
                controller.publish(
                    percentage,
                    SimulatorStage::Recording,
                    format!("{completed} of {total_events} events"),
                );
            }
            yield_to_browser().await;
        }
    }
    if !rows.is_empty() {
        cancellation.ensure_not_cancelled()?;
        database
            .import_simulation_batch(rows)
            .await
            .map_err(|source| EventPersistenceError::Storage {
                sequence: completed,
                source: source.into(),
            })?;
        audit = pending_audit;
    }
    controller.recorded(audit);
    if audit.practice_records == 0 {
        return Err(SimulatorTaskError::NoPracticeRecords);
    }
    if audit.game_records != scenario.game_visits {
        return Err(SimulatorTaskError::GameCountMismatch);
    }
    Ok(audit)
}

pub async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}
