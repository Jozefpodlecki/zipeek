use std::fmt::{Display, Formatter, Result as FmtResult};
use std::rc::Rc;
use thiserror::Error;
use zipeek_browser::storage::StorageGenerationError;
use zipeek_simulator::ScenarioBuildError;

use zipeek_application::simulation::{EventEncodingError, RecordingInvariantError};
use zipeek_services::learning::LearningHistoryError;
use zipeek_services::simulation::CatalogueLoadError;

#[derive(Debug, Error)]
pub enum EventPersistenceError {
    #[error(transparent)]
    Encoding(#[from] EventEncodingError),
    #[error("Cannot save simulation batch ending at event {sequence}: {source}")]
    Storage {
        sequence: usize,
        #[source]
        source: LearningHistoryError,
    },
}

#[derive(Debug, Error)]
pub enum SimulatorTaskError {
    #[error(transparent)]
    StorageGeneration(#[from] StorageGenerationError),
    #[error(transparent)]
    Simulation(#[from] ScenarioBuildError),
    #[error(transparent)]
    Catalogue(#[from] CatalogueLoadError),
    #[error(transparent)]
    Persistence(#[from] EventPersistenceError),
    #[error("Simulation exercise {0} is unavailable in this product or dictionary; set its weight to zero before starting")]
    UnregisteredExercise(String),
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
    #[error("Generated scenario contains no Practice evidence")]
    NoPracticeRecords,
    #[error("Simulation finished without a valid preview or committed recording summary")]
    InvalidCompletion,
    #[error("Committed parent record counts do not match the generated scenario")]
    RecordCountMismatch,
}

impl From<EventEncodingError> for SimulatorTaskError {
    fn from(error: EventEncodingError) -> Self {
        EventPersistenceError::from(error).into()
    }
}

impl From<RecordingInvariantError> for SimulatorTaskError {
    fn from(error: RecordingInvariantError) -> Self {
        match error {
            RecordingInvariantError::NoPracticeRecords => Self::NoPracticeRecords,
            RecordingInvariantError::RecordCountMismatch => Self::RecordCountMismatch,
        }
    }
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
            SimulatorTaskError::UnregisteredExercise(_) => "SIMULATOR_EXERCISE_UNAVAILABLE",
            SimulatorTaskError::Persistence(_) => "SIMULATOR_PERSISTENCE",
            SimulatorTaskError::InvalidHistoricalEnd => "SIMULATOR_DATE",
            SimulatorTaskError::ReplaceHistory(_) => "SIMULATOR_REPLACE_HISTORY",
            SimulatorTaskError::EncodeStudySets(_) => "SIMULATOR_ENCODE_STUDY_SETS",
            SimulatorTaskError::SaveStudySet { .. } => "SIMULATOR_SAVE_STUDY_SET",
            SimulatorTaskError::InvalidCompletion => "SIMULATOR_INVALID_COMPLETION",
            SimulatorTaskError::NoPracticeRecords => "SIMULATOR_NO_PRACTICE",
            SimulatorTaskError::RecordCountMismatch => "SIMULATOR_RECORD_COUNT",
        }
    }
}

impl PartialEq for SimulatorFailure {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Display for SimulatorFailure {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        Display::fmt(self.0.as_ref(), formatter)
    }
}
