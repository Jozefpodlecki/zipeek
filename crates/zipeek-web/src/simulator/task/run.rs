use std::rc::Rc;
use crate::app::exercise_is_registered;
use zipeek_services::dictionary::Database;
use zipeek_simulator::EXERCISES;
use zipeek_application::simulation::{RecordingSummary, encode_study_sets, record_scenario};
use zipeek_browser::storage::StorageGeneration;
use zipeek_games::icon_pairs::all_words;
use zipeek_simulator::{
    CancellationToken, GenerationObserver, GenerationOperation, IconPairIdentity, Scenario,
    ScenarioConfiguration, SimulatedActivity, generate_scenario,
};

use chrono::{DateTime, Utc};
use zipeek_browser::time::yield_to_browser;
use zipeek_services::database::DatabaseService;

use crate::courses::MaterialRepository;
use crate::simulator::SimulatorRepository;
use zipeek_services::learning::LearningHistoryRepository;

use super::{
    ResponsivenessOperation, RunMode, SimulatorStage, SimulatorTaskController, StoragePhase,
    error::SimulatorTaskError,
};

use super::recording::{GENERATION_PROGRESS, RecordingAdapter, ensure_generation};

pub async fn execute(
    configuration: ScenarioConfiguration,
    end_at: DateTime<Utc>,
    mode: RunMode,
    cancellation: &CancellationToken,
    controller: &SimulatorTaskController,
    database: &DatabaseService,
    queries: &SimulatorRepository,
    exercise_catalogue: &Database,
    courses: &MaterialRepository,
    generation: Option<&StorageGeneration>,
) -> Result<Option<RecordingSummary>, SimulatorTaskError> {
    cancellation.ensure_not_cancelled()?;
    ensure_generation(generation)?;
    if let Some((exercise, _)) = EXERCISES.iter()
        .zip(configuration.activity_distribution.exercises.iter())
        .find(|(exercise, weight)| **weight > 0 && !exercise_is_registered(exercise_catalogue, exercise.slug()))
    {
        return Err(SimulatorTaskError::UnregisteredExercise(exercise.slug().to_owned()));
    }
    controller.publish(
        0,
        SimulatorStage::Preflight,
        "Loading catalogue identities".to_owned(),
    );
    yield_to_browser().await;
    cancellation.ensure_not_cancelled()?;
    let icon_words = all_words()
        .into_iter()
        .map(|word| IconPairIdentity {
            icon_key: word.icon_key,
            hanzi: word.hanzi,
            pinyin: word.pinyin,
        })
        .collect();
    let catalogue = queries
        .load_catalogue(courses, &configuration, icon_words)
        .await?;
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
    if let Some(attempt) = scenario.sessions.iter().filter_map(|session| match &session.activity {
        SimulatedActivity::Practice(attempts) => Some(attempts),
        SimulatedActivity::Game(_) => None,
    }).flatten().find(|attempt| !exercise_is_registered(exercise_catalogue, attempt.exercise_id)) {
        return Err(SimulatorTaskError::UnregisteredExercise(attempt.exercise_id.to_owned()));
    }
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
    controller.publish(
        GENERATION_PROGRESS,
        SimulatorStage::Recording,
        "Writing simulated events".to_owned(),
    );
    let port = RecordingAdapter {
        controller,
        database,
        generation,
    };
    let summary = record_scenario(
        &scenario,
        &catalogue,
        &sets,
        configuration.seed,
        cancellation,
        &port,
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
    Ok(Rc::new(
        generate_scenario(
            configuration,
            end_at,
            generation_progress,
            cancellation,
            controller,
            yield_to_browser,
        )
        .await?,
    ))
}

impl GenerationObserver for SimulatorTaskController {
    fn measure<T>(&self, operation: GenerationOperation, work: impl FnOnce() -> T) -> T {
        let operation = match operation {
            GenerationOperation::Setup => ResponsivenessOperation::ScenarioSetup,
            GenerationOperation::Advance => ResponsivenessOperation::GenerationStep,
            GenerationOperation::Finalize => ResponsivenessOperation::ScenarioFinalization,
        };
        SimulatorTaskController::measure(self, operation, work)
    }

    fn progressed(&self, percentage: usize, completed: usize, total: usize) {
        self.publish(
            percentage,
            SimulatorStage::Generating,
            format!("{completed} of {total} batches"),
        );
    }
}
