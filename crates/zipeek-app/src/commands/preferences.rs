use tauri::{AppHandle, Emitter, Manager, async_runtime::spawn_blocking, command};
use zipeek_application::preferences::*;
use zipeek_native::preferences::NativePreferences;

#[command]
pub async fn preferences_read(app: AppHandle) -> Result<PreferenceSnapshot, String> {
    spawn_blocking(move || app.state::<NativePreferences>().read())
        .await
        .map_err(|error| error.to_string())?
}

#[command]
pub async fn preferences_update(
    app: AppHandle,
    changes: Vec<PreferenceChange>,
) -> Result<PreferenceCommit, String> {
    #[cfg(desktop)]
    let _access = app
        .state::<crate::windows::ApplicationWindows>()
        .operation()
        .await?;
    spawn_blocking(move || {
        let commit = app.state::<NativePreferences>().update(&changes)?;
        if commit.changed
            && let Err(error) = app.emit("zipeek-preferences-changed", commit.snapshot.revision)
        {
            tracing::error!(event = "preference_notification_failed", %error);
        }
        Ok(commit)
    })
    .await
    .map_err(|error| error.to_string())?
}
