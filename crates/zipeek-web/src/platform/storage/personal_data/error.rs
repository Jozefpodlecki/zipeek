use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Debug, Error)]
pub enum PersonalDataError {
    #[error("Invalid backup: {0}")]
    InvalidBackup(String),
    #[error("Unsupported personal-data category: {0}")]
    UnknownCategory(String),
    #[error("Browser storage operation failed: {0}")]
    Storage(String),
    #[error("Storage mutation failed: {operation}; rollback {rollback}")]
    PartialRollback { operation: String, rollback: String },
    #[error("Private file operation failed: {0}")]
    Opfs(String),
    #[error(transparent)]
    StorageOperation(#[from] zipeek_db::wasm::PrivateStorageError),
    #[error("Private storage is unavailable: {0}")]
    PrivateStorage(#[source] std::rc::Rc<zipeek_db::wasm::PrivateStorageError>),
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
