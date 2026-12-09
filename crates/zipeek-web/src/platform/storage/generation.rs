use web_sys::Window;
use zipeek_browser::js_interop::JsInteropError;
use zipeek_browser::storage::{session_storage, StorageGenerationError};

const ONBOARDING_KEY: &str = "zipeek.external-reset.onboarding.v1";

pub fn reset_onboarding_pending(window: &Window) -> Result<bool, StorageGenerationError> {
    Ok(session_storage(window)?
        .get_item(ONBOARDING_KEY)
        .map_err(|error| JsInteropError::new("Reading reset onboarding state", error))?
        .is_some())
}

pub fn finish_reset_onboarding(window: &Window) -> Result<(), StorageGenerationError> {
    session_storage(window)?
        .remove_item(ONBOARDING_KEY)
        .map_err(|error| JsInteropError::new("Completing reset onboarding", error))?;
    Ok(())
}

pub fn reload_for_onboarding(window: &Window) -> Result<(), StorageGenerationError> {
    session_storage(window)?
        .set_item(ONBOARDING_KEY, "pending")
        .map_err(|error| JsInteropError::new("Saving reset onboarding state", error))?;
    let location = window.location();
    let mut url = location
        .href()
        .map_err(|error| JsInteropError::new("Reading application URL", error))?;
    url.truncate(url.find('#').unwrap_or(url.len()));
    url.push_str("#/");
    location
        .replace(&url)
        .map_err(|error| JsInteropError::new("Returning to application home", error))?;
    location
        .reload()
        .map_err(|error| JsInteropError::new("Reloading application", error))?;
    Ok(())
}
