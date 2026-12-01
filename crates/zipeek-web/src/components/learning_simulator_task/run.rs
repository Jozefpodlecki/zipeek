use std::rc::Rc;

use chrono::{DateTime, Utc};
use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use web_sys::Document;
use zipeek_services::database::DatabaseService;

use crate::services::database::WordQueryService;
use crate::services::learning_history;
use crate::services::learning_simulator::{
    AdvanceOptions, CancellationToken, RecordingAudit, Scenario, ScenarioBuilder,
    ScenarioConfiguration, SimulatorCatalogue, persist_event,
};

use super::{SimulatorTaskController, error::SimulatorTaskError, verification};

const GENERATION_PROGRESS: usize = 35;
const RECORDING_PROGRESS: usize = 60;

pub(super) async fn execute(
    configuration: ScenarioConfiguration,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    document: &Document,
    queries: &WordQueryService,
) -> Result<(Rc<Scenario>, RecordingAudit), SimulatorTaskError> {
    let scenario = generate(configuration, cancellation, controller).await?;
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
    learning_history::erase(database, document)
        .await
        .map_err(SimulatorTaskError::LearningHistory)?;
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
    controller.publish(95, "Verifying", "Reading saved Practice evidence".to_owned());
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
    audit.verified_study_set_records=verified.sets;
    audit.observation_records=verified.observations;
    audit.verified_observation_records=verified.observations;
    audit.projection_records=verified.projections;
    cancellation.ensure_not_cancelled()?;
    controller.publish(100, "Complete", "Stored Practice evidence verified".to_owned());
    Ok((Rc::new(scenario), audit))
}

async fn generate(
    configuration: ScenarioConfiguration,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
) -> Result<Scenario, SimulatorTaskError> {
    let mut builder = ScenarioBuilder::new(configuration, historical_end()?)?;
    let mut reported = 0;
    loop {
        cancellation.ensure_not_cancelled()?;
        let report = builder.advance(cancellation, AdvanceOptions::default())?;
        let percentage = report.percentage(GENERATION_PROGRESS).min(GENERATION_PROGRESS);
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
    let scenario = builder.finish()?;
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
    let sets=crate::services::learning_simulator::encode_study_sets(seed,&scenario.earliest,catalogue).map_err(SimulatorTaskError::LearningHistory)?;
    for set in sets {
        cancellation.ensure_not_cancelled()?;
        learning_history::commit(database,document,&set.session_id,&set.evidence).await.map_err(SimulatorTaskError::LearningHistory)?;
        audit.study_set_records+=1;
        yield_to_browser().await;
    }
    for event in scenario.events() {
        cancellation.ensure_not_cancelled()?;
        let completed = event.sequence.index() + 1;
        let outcome = persist_event(database, document, seed, event, catalogue, cancellation).await?;
        audit.observe(outcome);
        let percentage = GENERATION_PROGRESS + completed * RECORDING_PROGRESS / total_events;
        if percentage != reported {
            reported = percentage;
            controller.publish(
                percentage,
                "Recording",
                format!("{completed} of {total_events} events"),
            );
        }
        yield_to_browser().await;
    }
    if audit.practice_records == 0 {
        return Err(SimulatorTaskError::NoPracticeRecords);
    }
    if audit.game_records != scenario.game_visits {
        return Err(SimulatorTaskError::GameCountMismatch);
    }
    Ok(audit)
}

fn historical_end() -> Result<DateTime<Utc>, SimulatorTaskError> {
    Utc::now()
        .date_naive()
        .pred_opt()
        .and_then(|day| day.and_hms_opt(23, 59, 0))
        .map(|value| value.and_utc())
        .ok_or(SimulatorTaskError::InvalidHistoricalEnd)
}

pub(super) async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}




