use tauri::{State, command};
use zipeek_native::downloads::NativeDownloads;

use super::error::CommandError;
use zipeek_native::services::*;

#[command]
pub async fn start_service(
    service: String,
    services: State<'_, NativeServices>,
    downloads: State<'_, NativeDownloads>,
) -> Result<ServiceStatus, CommandError> {
    Ok(services
        .start_configured(downloads.inner().clone(), service)
        .await?)
}

#[command]
pub async fn service_startup_enabled(
    store: State<'_, ServiceStartupStore>,
) -> Result<bool, CommandError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.enabled())
        .await
        .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
        .map_err(|error| {
            ServiceError::ProcessFailure(format!("Read service startup settings: {error}")).into()
        })
}

#[command]
pub async fn save_service_startup(
    enabled: bool,
    store: State<'_, ServiceStartupStore>,
) -> Result<bool, CommandError> {
    let store = store.inner().clone();
    tauri::async_runtime::spawn_blocking(move || store.save(enabled))
        .await
        .map_err(|error| ServiceError::TaskFailure(error.to_string()))?
        .map_err(|error| {
            ServiceError::ProcessFailure(format!("Save service startup settings: {error}")).into()
        })
}

#[command]
pub async fn stop_service(
    service: String,
    services: State<'_, NativeServices>,
) -> Result<ServiceStatus, CommandError> {
    Ok(services.stop(service).await?)
}

#[command]
pub async fn service_status(
    service: String,
    services: State<'_, NativeServices>,
) -> Result<ServiceStatus, CommandError> {
    Ok(services.status(service).await?)
}
