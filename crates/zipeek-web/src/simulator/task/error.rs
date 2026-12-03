use thiserror::Error;
use zipeek_simulator::ScenarioBuildError;

use crate::simulator::engine::CatalogueError;
use crate::simulator::engine::EventPersistenceError;

use super::verification::RecordingVerificationError;

#[derive(Debug, Error)]
pub(super) enum SimulatorTaskError {
    #[error(transparent)]
    Simulation(#[from] ScenarioBuildError),
    #[error(transparent)]
    Catalogue(#[from] CatalogueError),
    #[error(transparent)]
    Persistence(#[from] EventPersistenceError),
    #[error("Unable to determine historical simulation end date")]
    InvalidHistoricalEnd,
    #[error("Unable to replace saved learning history: {0}")]
    LearningHistory(String),
    #[error(transparent)]
    Verification(#[from] RecordingVerificationError),
    #[error("Generated scenario contains no Practice evidence")]
    NoPracticeRecords,
    #[error("Game event count does not match recorded discrepancies")]
    GameCountMismatch,
}
