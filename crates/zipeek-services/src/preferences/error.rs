use serde_json::Error as JsonError;
use thiserror::Error;
use wasm_bindgen::JsValue;
use zipeek_browser::storage::StorageGenerationError;

#[derive(Debug, Error)]
pub enum PreferencesError {
    #[error(transparent)]
    Policy(#[from] zipeek_application::preferences::PreferenceError),
    #[error(transparent)]
    Lock(#[from] zipeek_browser::storage::BrowserLockError),
    #[error(transparent)]
    Native(#[from] crate::TauriError),
    #[error("Preference storage unavailable: {0}")]
    Unavailable(String),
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
