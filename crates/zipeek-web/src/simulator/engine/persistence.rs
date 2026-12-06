use super::{
    recording::EventPersistence, evidence::encode_practice_event, identity::SimulatorCatalogue,
};
use crate::statistics::LearningHistoryError;
use thiserror::Error;
use zipeek_db::contracts::HistoryRow;
use zipeek_simulator::{SimulationEvent, SimulationEventKind};

#[derive(Debug, Error)]
pub enum EventPersistenceError {
    #[error("Cannot encode simulated event {sequence}: {reason}")]
    Encoding { sequence: usize, reason: String },
    #[error("Cannot save simulation batch ending at event {sequence}: {source}")]
    Storage {
        sequence: usize,
        #[source]
        source: LearningHistoryError,
    },
}

pub fn prepare_event(
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
) -> Result<(Vec<HistoryRow>, EventPersistence), EventPersistenceError> {
    let sequence = event.sequence.index();
    let rows = encode_practice_event(seed, event, catalogue)
        .map_err(|reason| EventPersistenceError::Encoding { sequence, reason })?;
    let outcome = match event.kind {
        SimulationEventKind::PracticeCompleted(_) => EventPersistence::PracticeRecords(rows.len()),
        SimulationEventKind::GameCompleted(_) => EventPersistence::GameRecords(rows.len()),
    };
    Ok((rows, outcome))
}
