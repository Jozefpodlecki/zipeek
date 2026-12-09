use zipeek_browser::storage::StorageGenerationError;
use thiserror::Error;
use wasm_bindgen::JsValue;

#[derive(Debug, Error)]
pub enum PreferencesError {
    #[error(transparent)]
    Generation(#[from] StorageGenerationError),
    #[error("Invalid preferences: {0}")]
    Invalid(#[source] serde_json::Error),
    #[error("Cannot read preferences: {0:?}")]
    Read(JsValue),
    #[error("Cannot serialize preferences: {0}")]
    Serialize(#[source] serde_json::Error),
    #[error("Cannot save preferences: {0:?}")]
    Write(JsValue),
}
