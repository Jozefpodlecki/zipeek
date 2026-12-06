use std::rc::Rc;
use thiserror::Error;
use zipeek_simulator::ScenarioBuildError;

use crate::simulator::engine::CatalogueError;
use crate::simulator::engine::EventPersistenceError;
use crate::statistics::LearningHistoryError;

use super::verification::RecordingVerificationError;

#[derive(Debug, Error)]
pub enum SimulatorTaskError {
    #[error(transparent)]
    StorageGeneration(#[from] crate::platform::storage::StorageGenerationError),
    #[error(transparent)]
    Simulation(#[from] ScenarioBuildError),
    #[error(transparent)]
    Catalogue(#[from] CatalogueError),
    #[error(transparent)]
    Persistence(#[from] EventPersistenceError),
    #[error("Unable to determine historical simulation end date")]
    InvalidHistoricalEnd,
    #[error("Unable to replace saved learning history: {0}")]
    ReplaceHistory(#[source] LearningHistoryError),
    #[error("Cannot encode simulated study sets: {0}")]
    EncodeStudySets(String),
    #[error("Cannot save simulated study set {id}: {source}")]
    SaveStudySet {
        id: String,
        #[source]
        source: LearningHistoryError,
    },
    #[error(transparent)]
    Verification(#[from] RecordingVerificationError),
    #[error("Generated scenario contains no Practice evidence")]
    NoPracticeRecords,
    #[error("Simulation finished without a valid preview or verified recording audit")]
    InvalidCompletion,
    #[error("Game event count does not match recorded discrepancies")]
    GameCountMismatch,
}

#[derive(Clone, Debug)]
pub struct SimulatorFailure(Rc<SimulatorTaskError>);

impl SimulatorFailure {
    pub fn new(error: SimulatorTaskError) -> Self {
        Self(Rc::new(error))
    }

    pub fn code(&self) -> &'static str {
        match self.0.as_ref() {
            SimulatorTaskError::StorageGeneration(_) => "SIMULATOR_STORAGE_GENERATION",
            SimulatorTaskError::Simulation(_) => "SIMULATOR_GENERATION",
            SimulatorTaskError::Catalogue(_) => "SIMULATOR_CATALOGUE",
            SimulatorTaskError::Persistence(_) => "SIMULATOR_PERSISTENCE",
            SimulatorTaskError::InvalidHistoricalEnd => "SIMULATOR_DATE",
            SimulatorTaskError::ReplaceHistory(_) => "SIMULATOR_REPLACE_HISTORY",
            SimulatorTaskError::EncodeStudySets(_) => "SIMULATOR_ENCODE_STUDY_SETS",
            SimulatorTaskError::SaveStudySet { .. } => "SIMULATOR_SAVE_STUDY_SET",
            SimulatorTaskError::Verification(_) => "SIMULATOR_VERIFICATION",
            SimulatorTaskError::InvalidCompletion => "SIMULATOR_INVALID_COMPLETION",
            SimulatorTaskError::NoPracticeRecords => "SIMULATOR_NO_PRACTICE",
            SimulatorTaskError::GameCountMismatch => "SIMULATOR_GAME_COUNT",
        }
    }
}

impl PartialEq for SimulatorFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Display for SimulatorFailure {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.0.as_ref(), formatter)
    }
}
