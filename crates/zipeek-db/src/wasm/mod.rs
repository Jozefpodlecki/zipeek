use zipeek_browser::js_interop::JsInteropError;
mod acquisition;
mod bundle;
mod crypto;
mod deadline;
mod duckdb;
pub mod duckdb_api;
mod error;
mod http;
mod manifest;
mod persistence_simulator;
mod personal_history;
mod personal_storage;
mod probe;
mod recognition_history;
mod rows;
mod sentence_bank;
pub use acquisition::PersonalMaterialAcquisitions;
mod session;
mod transport;
mod exercise_catalogue;
mod visual;

pub use bundle::{BaseBundle, BaseBundleError, BaseBundleInner};
pub use crypto::*;
pub use duckdb::{DuckDb, DuckDbInfo};
pub use error::{DbError, DuckDbError};
pub use http::*;
pub use persistence_simulator::{PersonalPersistenceSimulator, SimulationCheckpoint};
pub use personal_history::{
    HistoryRows, PersonalHistoryError, PersonalLearningHistory, SnapshotError,
};
pub use probe::{PersonalDbProbe, ProbeError, ProbeReport};
pub use recognition_history::{PersonalRecognitionHistory, RecognitionRecord};
pub use transport::{AssetIntegrityError, DecompressionError, DictionaryTransportError};

pub use manifest::DictionaryManifestError;
pub use personal_storage::{PersonalDatabase, PersonalDatabaseError};

pub use sentence_bank::PersonalSentenceBank;

fn is_memory_trap(error: &JsInteropError) -> bool {
    error
        .message()
        .to_ascii_lowercase()
        .contains("memory access out of bounds")
}
