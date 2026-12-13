use serde_json::Error as JsonError;
use thiserror::Error;
use wasm_bindgen::JsValue;
use zipeek_browser::storage::StorageGenerationError;

#[derive(Debug, Error)]
pub enum PreferencesError {
    #[error("The AI provider is not available on this platform")]
    UnsupportedAiProvider,
    #[error(transparent)]
    Generation(#[from] StorageGenerationError),
    #[error("Invalid preferences: {0}")]
    Invalid(#[source] JsonError),
    #[error("Cannot read preferences: {0:?}")]
    Read(JsValue),
    #[error("Cannot serialize preferences: {0}")]
    Serialize(#[source] JsonError),
    #[error("Cannot save preferences: {0:?}")]
    Write(JsValue),
}
