use zipeek_application::personal_data::BackupError;
use std::rc::Rc;
use thiserror::Error;
use wasm_bindgen::JsValue;
use zipeek_browser::storage::PrivateStorageError;

#[derive(Debug, Error)]
pub enum PersonalDataError {
    #[error("Invalid backup: {0}")]
    InvalidBackup(String),
    #[error(transparent)]
    Backup(#[from] BackupError),
    #[error("Browser storage operation failed: {0}")]
    Storage(String),
    #[error("Storage mutation failed: {operation}; rollback {rollback}")]
    PartialRollback { operation: String, rollback: String },
    #[error("Private file operation failed: {0}")]
    Opfs(String),
    #[error(transparent)]
    StorageOperation(#[from] PrivateStorageError),
    #[error("Private storage is unavailable: {0}")]
    PrivateStorage(#[source] Rc<PrivateStorageError>),
    #[error("{operation}; cleanup also failed: {cleanup}")]
    Cleanup {
        #[source]
        operation: Box<PersonalDataError>,
        cleanup: Box<PersonalDataError>,
    },
    #[error("File selection or download failed: {0}")]
    File(String),
    #[error("Browser API operation failed: {0}")]
    Browser(String),
}

impl From<JsValue> for PersonalDataError {
    fn from(value: JsValue) -> Self {
        Self::Browser(format!("{value:?}"))
    }
}
