use tauri::{AppHandle, Manager, async_runtime::spawn_blocking, command};
use zipeek_db::resource_settings::{DatabaseResourceSettings, DatabaseResourceStatus};
use zipeek_native::database::{DatabaseError, ResourceSettingsStore};

use super::error::CommandError;

#[command]
pub async fn database_resource_settings(app: AppHandle) -> Result<DatabaseResourceStatus, CommandError> {
    let status = spawn_blocking(move || app.state::<ResourceSettingsStore>().status())
        .await
        .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
        .map_err(DatabaseError::from)?;
    Ok(status)
}

#[command]
pub async fn save_database_resource_settings(settings: DatabaseResourceSettings, app: AppHandle) -> Result<DatabaseResourceStatus, CommandError> {
    let status = spawn_blocking(move || app.state::<ResourceSettingsStore>().save(settings))
        .await
        .map_err(|error| DatabaseError::TaskFailure(error.to_string()))?
        .map_err(DatabaseError::from)?;
    Ok(status)
}
