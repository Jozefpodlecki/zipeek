use super::{evidence::encode_practice_event, identity::SimulatorCatalogue};
use crate::statistics::{LearningHistoryError, LearningHistoryRepository};
use thiserror::Error;
use zipeek_services::database::DatabaseService;
use zipeek_simulator::{CancellationToken, SimulationEvent, SimulationEventKind};

#[derive(Debug, Error)]
pub enum EventPersistenceError {
    #[error("Simulation stopped")]
    Cancelled,
    #[error("Cannot encode simulated event {sequence}: {reason}")]
    Encoding { sequence: usize, reason: String },
    #[error("Cannot save simulated event {sequence}: {source}")]
    Storage {
        sequence: usize,
        #[source]
        source: LearningHistoryError,
    },
}
use super::audit::EventPersistence;

pub async fn persist_event(
    database: &DatabaseService,
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
    cancellation: &CancellationToken,
) -> Result<EventPersistence, EventPersistenceError> {
    if cancellation.is_cancelled() {
        return Err(EventPersistenceError::Cancelled);
    }
    let sequence = event.sequence.index();
    let rows = encode_practice_event(seed, event, catalogue)
        .map_err(|reason| EventPersistenceError::Encoding { sequence, reason })?;
    let count = rows.len();
    for record in rows {
        if cancellation.is_cancelled() {
            return Err(EventPersistenceError::Cancelled);
        }
        LearningHistoryRepository::new(database.clone())
            .commit(&record.session_id, &record.evidence)
            .await
            .map_err(|source| EventPersistenceError::Storage { sequence, source })?;
    }
    Ok(match event.kind {
        SimulationEventKind::PracticeCompleted(_) => EventPersistence::PracticeRecords(count),
        SimulationEventKind::GameCompleted(_) => EventPersistence::GameRecords(count),
    })
}
