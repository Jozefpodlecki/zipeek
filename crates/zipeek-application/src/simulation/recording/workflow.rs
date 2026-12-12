use std::future::Future;
use std::mem::replace;

use thiserror::Error;
use zipeek_db::contracts::HistoryRow;
use zipeek_db::learning::simulation::IMPORT_BATCH_EVENTS;
use zipeek_simulator::{CancellationToken, Scenario, ScenarioBuildError, SimulatorCatalogue};

use super::RecordingSummary;
use crate::simulation::evidence::{EventEncodingError, prepare_event};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum RecordingInvariantError {
    #[error("Generated scenario contains no Practice evidence")]
    NoPracticeRecords,
    #[error("Committed parent record counts do not match the generated scenario")]
    RecordCountMismatch,
}

pub trait RecordingPort {
    type Error: From<ScenarioBuildError> + From<EventEncodingError> + From<RecordingInvariantError>;

    fn ensure_current(&self) -> Result<(), Self::Error>;
    fn measure_preparation<T>(&self, work: impl FnOnce() -> T) -> T;
    fn import_study_sets(
        &self,
        rows: &[HistoryRow],
    ) -> impl Future<Output = Result<(), Self::Error>>;
    fn import_learning_events(
        &self,
        rows: Vec<HistoryRow>,
        completed: usize,
    ) -> impl Future<Output = Result<(), Self::Error>>;
    fn recorded(&self, summary: RecordingSummary);
    fn progressed(&self, completed: usize, total: usize);
    fn yield_control(&self) -> impl Future<Output = ()>;
}

pub async fn record_scenario<P: RecordingPort>(
    scenario: &Scenario,
    catalogue: &SimulatorCatalogue,
    sets: &[HistoryRow],
    seed: u64,
    cancellation: &CancellationToken,
    port: &P,
) -> Result<RecordingSummary, P::Error> {
    let total_events = scenario.sessions.len().max(1);
    let mut summary = RecordingSummary::default();
    for batch in sets.chunks(IMPORT_BATCH_EVENTS) {
        cancellation.ensure_not_cancelled()?;
        port.ensure_current()?;
        port.import_study_sets(batch).await?;
        summary.study_set_records += batch.len();
        port.recorded(summary);
        port.yield_control().await;
    }
    let mut rows = Vec::with_capacity(IMPORT_BATCH_EVENTS);
    let mut pending_summary = summary;
    let mut completed = 0;
    for event in scenario.events() {
        cancellation.ensure_not_cancelled()?;
        completed = event.sequence.index() + 1;
        let (event_rows, outcome) =
            port.measure_preparation(|| prepare_event(seed, event, catalogue))?;
        rows.extend(event_rows);
        pending_summary.observe(outcome);
        if rows.len() >= IMPORT_BATCH_EVENTS || completed == total_events {
            port.ensure_current()?;
            port.import_learning_events(
                replace(&mut rows, Vec::with_capacity(IMPORT_BATCH_EVENTS)),
                completed,
            )
            .await?;
            summary = pending_summary;
            port.recorded(summary);
            port.progressed(completed, total_events);
            port.yield_control().await;
        }
    }
    if !rows.is_empty() {
        cancellation.ensure_not_cancelled()?;
        port.ensure_current()?;
        port.import_learning_events(rows, completed).await?;
        summary = pending_summary;
    }
    port.recorded(summary);
    if summary.practice_records == 0 {
        return Err(RecordingInvariantError::NoPracticeRecords.into());
    }
    if summary.game_records != scenario.game_visits
        || summary.practice_records != scenario.sessions.len() - scenario.game_visits
        || summary.study_set_records != sets.len()
    {
        return Err(RecordingInvariantError::RecordCountMismatch.into());
    }
    Ok(summary)
}
