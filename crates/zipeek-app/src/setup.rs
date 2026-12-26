use std::{error::Error as StdError, io::Error as IoError, sync::Mutex};
use tauri::{App, Manager};
use tracing::info;
use zipeek_logging::init_with_default_file;

#[cfg(target_os = "android")]
use crate::android;
use crate::readiness::HostReadiness;

#[cfg(desktop)]
mod desktop;

pub fn setup(app: &mut App) -> Result<(), Box<dyn StdError>> {
    let result = initialize(app);
    let readiness = app.state::<HostReadiness>();
    match &result {
        Ok(()) => readiness.ready(),
        Err(error) => readiness.fail(error.to_string()),
    }
    result
}

fn initialize(app: &mut App) -> Result<(), Box<dyn StdError>> {
    let data_root = app.path().app_local_data_dir()?;
    let log_file = data_root.join("logs").join("app.log");
    let logging = init_with_default_file(
        "warn,zipeek_app=info,zipeek_native::refinement=info",
        Some(&log_file),
    )
    .map_err(|error| IoError::other(format!("Cannot initialize application logs: {error}")))?;
    app.manage(Mutex::new(logging));
    app.manage(
        zipeek_native::preferences::NativePreferences::open(&data_root).map_err(IoError::other)?,
    );
    #[cfg(desktop)]
    app.manage(
        crate::windows::ApplicationWindows::new(app.handle().clone()).map_err(IoError::other)?,
    );
    #[cfg(desktop)]
    info!(event = "desktop_started", "Native diagnostics initialized");
    #[cfg(not(desktop))]
    info!(event = "host_started", "Native diagnostics initialized");
    #[cfg(desktop)]
    return desktop::setup(app, data_root);
    #[cfg(target_os = "android")]
    return android::setup(app, data_root);
    #[cfg(not(any(desktop, target_os = "android")))]
    Err(IoError::other("Unsupported native platform").into())
}
