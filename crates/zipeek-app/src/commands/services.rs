use tauri::{State, command};
use zipeek_native::downloads::NativeDownloads;

use super::error::CommandError;
use zipeek_native::services::{NativeServices, ServiceError, ServiceStatus};

#[command]
pub async fn start_service(
    service: String,
    services: State<'_, NativeServices>,
    downloads: State<'_, NativeDownloads>,
) -> Result<ServiceStatus, CommandError> {
    let downloads = downloads.inner().clone();
    let model_service = service.clone();
    let models =
        tauri::async_runtime::spawn_blocking(move || downloads.environment(&model_service))
            .await
            .map_err(|error| {
                ServiceError::TaskFailure(format!("Cannot resolve service models: {error}"))
            })
            .and_then(|result| {
                result.map_err(|error| {
                    ServiceError::ProcessFailure(format!("Cannot resolve service models: {error}"))
                })
            });
    if let Err(error) = models.and_then(|models| services.configure_models(&service, models)) {
        let _ = services.record_start_preflight_failure(&service, &error);
        return Err(error.into());
    }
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
