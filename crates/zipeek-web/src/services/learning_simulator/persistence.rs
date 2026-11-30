use thiserror::Error;
use web_sys::Document;
use zipeek_services::database::DatabaseService;
use zipeek_simulator::{CancellationToken, SimulationEvent, SimulationEventKind};

use crate::services::learning_history;

use super::{evidence::encode_practice_event, identity::SimulatorCatalogue};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum EventPersistenceError {
    #[error("Simulation stopped")]
    Cancelled,
    #[error("Cannot encode simulated event {sequence}: {reason}")]
    Encoding { sequence: usize, reason: String },
    #[error("Cannot save simulated event {sequence}: {reason}")]
    Storage { sequence: usize, reason: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EventPersistence {
    PracticeRecords(usize),
    MissingGameJournal,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingAudit {
    pub practice_events: usize,
    pub practice_records: usize,
    pub missing_game_events: usize,
}

impl RecordingAudit {
    pub fn observe(&mut self, result: EventPersistence) {
        match result {
            EventPersistence::PracticeRecords(count) => {
                self.practice_events += 1;
                self.practice_records += count;
            }
            EventPersistence::MissingGameJournal => self.missing_game_events += 1,
        }
    }

    pub const fn has_discrepancies(&self) -> bool {
        self.missing_game_events > 0
    }
}


pub async fn persist_event(
    database: &DatabaseService,
    document: &Document,
    seed: u64,
    event: SimulationEvent<'_>,
    catalogue: &SimulatorCatalogue,
    cancellation: &CancellationToken,
) -> Result<EventPersistence, EventPersistenceError> {
    if cancellation.is_cancelled() {
        return Err(EventPersistenceError::Cancelled);
    }
    let sequence = event.sequence.index();
    match event.kind {
        SimulationEventKind::PracticeCompleted(_) => {
            let records = encode_practice_event(seed, event, catalogue).map_err(|reason| {
                EventPersistenceError::Encoding { sequence, reason }
            })?;
            let mut written = 0;
            for record in records {
                if cancellation.is_cancelled() {
                    return Err(EventPersistenceError::Cancelled);
                }
                learning_history::commit(database, document, &record.session_id, &record.evidence)
                    .await
                    .map_err(|reason| EventPersistenceError::Storage { sequence, reason })?;
                written += 1;
            }
            Ok(EventPersistence::PracticeRecords(written))
        }
        SimulationEventKind::GameCompleted(_) => Ok(EventPersistence::MissingGameJournal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recording_audit_exposes_unstored_game_events() {
        let mut audit = RecordingAudit::default();
        audit.observe(EventPersistence::PracticeRecords(2));
        audit.observe(EventPersistence::MissingGameJournal);
        assert_eq!(audit.practice_events, 1);
        assert_eq!(audit.practice_records, 2);
        assert_eq!(audit.missing_game_events, 1);
        assert!(audit.has_discrepancies());
    }
}
