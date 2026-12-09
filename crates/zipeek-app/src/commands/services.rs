use tauri::{State, command};

use super::error::CommandError;
use zipeek_native::services::{NativeServices, ServiceStatus};

#[command]
pub async fn start_service(
    service: String,
    services: State<'_, NativeServices>,
    downloads: State<'_, zipeek_native::downloads::NativeDownloads>,
) -> Result<ServiceStatus, CommandError> {
    let downloads = downloads.inner().clone();
    let model_service = service.clone();
    let models =
        tauri::async_runtime::spawn_blocking(move || downloads.environment(&model_service))
            .await
            .map_err(|error| zipeek_native::services::ServiceError::TaskFailure(error.to_string()))?
            .map_err(|error| zipeek_native::services::ServiceError::ProcessFailure(error.to_string()))?;
    services.configure_models(&service, models)?;
    Ok(services.start(service).await?)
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
