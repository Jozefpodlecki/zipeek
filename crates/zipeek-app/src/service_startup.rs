use tauri::{App, Manager};
use zipeek_native::{
    downloads::NativeDownloads,
    services::{NativeServices, ServiceKey, ServiceStartupStore},
};

pub fn initialize(app: &App, store: ServiceStartupStore) {
    let enabled = store.enabled();
    app.manage(store);
    match enabled {
        Ok(false) => return,
        Err(error) => {
            tracing::error!(%error, "Cannot read service startup settings; automatic startup skipped");
            return;
        }
        Ok(true) => {}
    }
    let services = app.state::<NativeServices>().inner().clone();
    let downloads = app.state::<NativeDownloads>().inner().clone();
    for kind in ServiceKey::ALL {
        let services = services.clone();
        let downloads = downloads.clone();
        tauri::async_runtime::spawn(async move {
            let service = kind.name();
            tracing::info!(service, "Starting service automatically");
            match services
                .start_configured(downloads, service.to_owned())
                .await
            {
                Ok(status) => tracing::info!(
                    service,
                    healthy = status.healthy,
                    "Automatic service startup finished"
                ),
                Err(error) => tracing::error!(service, %error, "Automatic service startup failed"),
            }
        });
    }
}
