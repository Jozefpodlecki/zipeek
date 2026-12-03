use std::rc::Rc;

use chrono::{DateTime, Utc};
use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use web_sys::Document;
use zipeek_services::database::DatabaseService;

use crate::platform::database::queries::WordQueryService;
use crate::statistics::{commit_learning_event, erase_learning_history};
use crate::simulator::engine::AdvanceOptions;
use crate::simulator::engine::CancellationToken;
use crate::simulator::engine::RecordingAudit;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioBuilder;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::engine::SimulatorCatalogue;
use crate::simulator::engine::persist_event;

use super::{SimulatorTaskController, StoragePhase, error::SimulatorTaskError, verification};

const GENERATION_PROGRESS: usize = 35;
const RECORDING_PROGRESS: usize = 60;

pub(super) async fn execute(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    document: &Document,
    queries: &WordQueryService,
) -> Result<(Rc<Scenario>, RecordingAudit), SimulatorTaskError> {
    let scenario = generate(configuration, end_at, cancellation, controller).await?;
    controller.generated(scenario.clone());
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        GENERATION_PROGRESS,
        "Resolving",
        "Loading catalogue identities".to_owned(),
    );
    yield_to_browser().await;
    let catalogue = SimulatorCatalogue::load(queries, &configuration).await?;
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        GENERATION_PROGRESS,
        "Replacing",
        "Clearing previous learning history".to_owned(),
    );
    controller.storage(StoragePhase::Replacing);
    erase_learning_history(database, document)
        .await
        .map_err(SimulatorTaskError::LearningHistory)?;
    controller.storage(StoragePhase::Recording);
    cancellation.ensure_not_cancelled()?;
    let mut audit = record(
        &scenario,
        &catalogue,
        configuration.seed,
        cancellation,
        controller,
        database,
        document,
    )
    .await?;
    cancellation.ensure_not_cancelled()?;
    controller.publish(
        95,
        "Verifying",
        "Reading saved Practice evidence".to_owned(),
    );
    let verified = verification::verify(
        &scenario,
        &catalogue,
        configuration.seed,
        cancellation,
        controller,
        database,
        document,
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
        "Complete",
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
                "Generating",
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
    document: &Document,
) -> Result<RecordingAudit, SimulatorTaskError> {
    controller.publish(
        GENERATION_PROGRESS,
        "Recording",
        "Writing simulated events".to_owned(),
    );
    let total_events = scenario.sessions.len().max(1);
    let mut reported = GENERATION_PROGRESS;
    let mut audit = RecordingAudit::default();
    let sets =
        crate::simulator::engine::encode_study_sets(seed, &scenario.earliest, catalogue)
            .map_err(SimulatorTaskError::LearningHistory)?;
    for set in sets {
        cancellation.ensure_not_cancelled()?;
        commit_learning_event(database, document, &set.session_id, &set.evidence)
            .await
            .map_err(SimulatorTaskError::LearningHistory)?;
        audit.study_set_records += 1;
        controller.recorded(audit);
        yield_to_browser().await;
    }
    for event in scenario.events() {
        cancellation.ensure_not_cancelled()?;
        let completed = event.sequence.index() + 1;
        let outcome =
            match persist_event(database, document, seed, event, catalogue, cancellation).await {
                Ok(outcome) => outcome,
                Err(error) => {
                    controller.recorded(audit);
                    return Err(error.into());
                }
            };
        audit.observe(outcome);
        let percentage = GENERATION_PROGRESS + completed * RECORDING_PROGRESS / total_events;
        if percentage != reported {
            reported = percentage;
            controller.recorded(audit);
            controller.publish(
                percentage,
                "Recording",
                format!("{completed} of {total_events} events"),
            );
        }
        yield_to_browser().await;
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

pub(super) async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}
