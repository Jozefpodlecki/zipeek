#[cfg(desktop)]
use tauri::Manager;
use tauri::{State, WebviewWindow, command};

use super::error::CommandError;
use crate::readiness::HostReadiness;

#[command]
pub async fn load(
    host: State<'_, HostReadiness>,
    window: WebviewWindow,
) -> Result<(), CommandError> {
    if let Err(error) = window.show() {
        eprintln!("Failed to show main window: {error}");
    }
    host.wait().await.map_err(CommandError::from)?;
    #[cfg(desktop)]
    window
        .app_handle()
        .state::<crate::windows::ApplicationWindows>()
        .connected(window.label())
        .map_err(zipeek_native::database::DatabaseError::Operation)?;
    Ok(())
}
