use crate::platform::storage::*;
use zipeek_services::ServiceFactory;

mod browser;
mod policy;
mod view;

use web_sys::{Location, Window};
use yew::Renderer;
use zipeek_browser::js_interop::JsInteropError;

use crate::app::environment::AppEnvironment;
use policy::{CONFIRMATION_KEY, RESET_HASH};
use zipeek_services::message;

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
struct NavigationError(#[from] JsInteropError);

pub fn request(window: &Window) -> Result<(), String> {
    browser::session_storage(window)?
        .set_item(CONFIRMATION_KEY, "confirmed")
        .map_err(message)?;
    reload_at(&window.location(), RESET_HASH).map_err(|error| error.to_string())
}

fn reload_at(location: &Location, hash: &str) -> Result<(), NavigationError> {
    let mut url = location
        .href()
        .map_err(|error| JsInteropError::new("Reading reset navigation URL", error))?;
    url.truncate(url.find('#').unwrap_or(url.len()));
    url.push_str(hash);
    location
        .replace(&url)
        .map_err(|error| JsInteropError::new("Replacing reset navigation URL", error))?;
    location
        .reload()
        .map_err(|error| JsInteropError::new("Reloading reset document", error))?;
    Ok(())
}

pub fn mount_if_requested(window: Window) -> Result<bool, String> {
    if window.location().hash().map_err(message)? != RESET_HASH {
        return Ok(false);
    }
    let document = window.document().ok_or("Document unavailable")?;
    let root = document
        .get_element_by_id("root")
        .ok_or("Application root unavailable")?;
    let native =
        AppEnvironment::detect_native_storage(&window).map_err(|error| error.to_string())?;
    if !native
        && document
            .query_selector("meta[name=zipeek-platform][content=desktop]")
            .map_err(message)?
            .is_some()
    {
        return Err(
            "Desktop reset requires the native Tauri bridge. Restart the desktop app and retry."
                .into(),
        );
    }
    let session = browser::session_storage(&window)?;
    let confirmed = session
        .get_item(CONFIRMATION_KEY)
        .map_err(message)?
        .as_deref()
        == Some("confirmed");
    session.remove_item(CONFIRMATION_KEY).map_err(message)?;
    Renderer::<view::ResetRunner>::with_root_and_props(
        root,
        view::Props {
            window,
            native,
            confirmed,
        },
    )
    .render();
    Ok(true)
}

async fn reset_data(window: &Window, native: bool) -> Result<(), String> {
    let database = if native {
        let services = ServiceFactory::create(window)
            .await
            .map_err(|error| error.to_string())?;
        if !services.runtime().uses_native_database() {
            return Err("Native reset requires a ready Tauri host".into());
        }
        Some(services.database())
    } else {
        None
    };
    let local = window
        .local_storage()
        .map_err(message)?
        .ok_or("Local storage unavailable")?;
    let session = browser::session_storage(window)?;
    if !window.is_secure_context() {
        return Err("Private storage requires a secure context".into());
    }
    let directory = browser::private_directory(window.navigator().storage()).await?;
    browser::clear_private_data(&directory).await?;
    if let Some(database) = database {
        database
            .reset_personal_data()
            .await
            .map_err(|error| error.to_string())?;
    }
    browser::clear_storage(&local)?;
    browser::clear_storage(&session)?;
    Ok(())
}

pub async fn reset(window: &Window, native: bool) -> Result<(), AppStorageError> {
    if native {
        return reset_data(window, true)
            .await
            .map_err(AppStorageError::Reset);
    }
    let session = AppStorageSession::new(&window.navigator())?;
    let window = window.clone();
    session
        .try_exclusive(move || async move {
            reset_data(&window, native)
                .await
                .map_err(AppStorageError::Reset)
        })
        .await
}
