use std::future::Future;

use zipeek_application::simulation::{RecordingPort, RecordingSummary};
use zipeek_browser::storage::StorageGeneration;
use zipeek_browser::time::yield_to_browser;
use zipeek_db::contracts::HistoryRow;
use zipeek_services::database::DatabaseService;

use super::error::{EventPersistenceError, SimulatorTaskError};
use super::{RecordingBatchKind, ResponsivenessOperation, SimulatorStage, SimulatorTaskController};

pub(super) const GENERATION_PROGRESS: usize = 35;
const RECORDING_PROGRESS: usize = 64;

pub(super) struct RecordingAdapter<'a> {
    pub controller: &'a SimulatorTaskController,
    pub database: &'a DatabaseService,
    pub generation: Option<&'a StorageGeneration>,
}

impl RecordingPort for RecordingAdapter<'_> {
    type Error = SimulatorTaskError;

    fn ensure_current(&self) -> Result<(), Self::Error> {
        ensure_generation(self.generation)
    }

    fn measure_preparation<T>(&self, work: impl FnOnce() -> T) -> T {
        self.controller
            .measure(ResponsivenessOperation::EventPreparation, work)
    }

    async fn import_study_sets(&self, batch: &[HistoryRow]) -> Result<(), Self::Error> {
        self.controller.batch_started(RecordingBatchKind::StudySets);
        self.database
            .import_simulation_batch(
                batch.to_vec(),
                self.controller.batch_progress(),
                self.controller.worker_diagnostics(),
            )
            .await
            .map_err(|source| SimulatorTaskError::SaveStudySet {
                id: batch[0].session_id.clone(),
                source: source.into(),
            })
    }

    async fn import_learning_events(
        &self,
        rows: Vec<HistoryRow>,
        completed: usize,
    ) -> Result<(), Self::Error> {
        self.controller
            .batch_started(RecordingBatchKind::LearningEvents);
        self.database
            .import_simulation_batch(
                rows,
                self.controller.batch_progress(),
                self.controller.worker_diagnostics(),
            )
            .await
            .map_err(|source| EventPersistenceError::Storage {
                sequence: completed,
                source: source.into(),
            })?;
        Ok(())
    }

    fn recorded(&self, summary: RecordingSummary) {
        self.controller.recorded(summary);
    }

    fn progressed(&self, completed: usize, total: usize) {
        let percentage = GENERATION_PROGRESS + completed * RECORDING_PROGRESS / total;
        self.controller.publish(
            percentage,
            SimulatorStage::Recording,
            format!("{completed} of {total} events"),
        );
    }

    fn yield_control(&self) -> impl Future<Output = ()> {
        yield_to_browser()
    }
}

pub(super) fn ensure_generation(
    generation: Option<&StorageGeneration>,
) -> Result<(), SimulatorTaskError> {
    if let Some(generation) = generation {
        generation.ensure_current()?;
    }
    Ok(())
}
