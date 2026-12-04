mod arrow;
mod browser_api;
mod browser_lock;
mod bundle;
mod deadline;
mod duckdb;
pub mod duckdb_api;
mod error;
mod http;
mod js_interop;
mod manifest;
mod persistence_simulator;
mod personal_history;
mod personal_storage;
mod private_storage;
mod probe;
mod recognition_history;
mod rows;
mod session;
mod transport;

pub use arrow::Arrow;
pub use browser_lock::{BrowserLockError, BrowserLockService};
pub use bundle::{BaseBundle, BaseBundleError, BaseBundleInner};
pub use duckdb::{DuckDb, DuckDbInfo};
pub use error::{DbError, DuckDbError};
pub use http::HttpError;
pub use js_interop::JsInteropError;
pub use persistence_simulator::{PersonalPersistenceSimulator, SimulationCheckpoint};
pub use personal_history::{
    HistoryRows, PersonalHistoryError, PersonalLearningHistory, SnapshotError,
};
pub use private_storage::*;
pub use probe::{PersonalDbProbe, ProbeError, ProbeReport};
pub use recognition_history::{PersonalRecognitionHistory, RecognitionRecord};
pub use transport::{AssetIntegrityError, DecompressionError, DictionaryTransportError};

pub use manifest::DictionaryManifestError;
pub use personal_storage::{PersonalDatabase, PersonalDatabaseError};
