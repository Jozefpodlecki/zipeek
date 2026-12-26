use mpsc::Receiver;
use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    },
    thread,
    time::Duration,
};
use zipeek_native::database::NativeDatabase;
use zipeek_native::downloads::NativeDownloads;
#[cfg(debug_assertions)]
use zipeek_native::refinement::NativeRefinement;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent};

use zipeek_native::multiplayer::NativeMultiplayer;
use zipeek_native::services::NativeServices;

const SHUTDOWN_EVENT: &str = "zipeek-shutdown";
const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(10);

fn wait_for_cleanup(
    receiver: Receiver<Result<(), String>>,
    timeout: Duration,
) -> Result<(), String> {
    receiver
        .recv_timeout(timeout)
        .map_err(|error| format!("Application shutdown did not complete: {error}"))?
        .map_err(|error| format!("Application shutdown failed: {error}"))
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ShutdownPhase {
    #[default]
    Idle,
    Closing,
    Failed,
}

#[derive(Default)]
pub struct Shutdown {
    installing: AtomicBool,
    phase: Mutex<ShutdownPhase>,
    exit_allowed: AtomicBool,
}

impl Shutdown {
    pub fn begin_install(&self) -> Result<(), String> {
        let phase = self
            .phase
            .lock()
            .map_err(|_| "Shutdown state unavailable")?;
        if *phase != ShutdownPhase::Idle || self.installing.swap(true, Ordering::AcqRel) {
            return Err("Application shutdown or installation is already running".into());
        }
        Ok(())
    }

    pub fn end_install(&self) {
        self.installing.store(false, Ordering::Release);
    }
    pub fn phase(&self) -> ShutdownPhase {
        *self.phase.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn begin(&self) -> bool {
        let mut phase = self.phase.lock().unwrap_or_else(|error| error.into_inner());
        if *phase != ShutdownPhase::Idle || self.installing.load(Ordering::Acquire) {
            return false;
        }
        *phase = ShutdownPhase::Closing;
        true
    }
}

#[tauri::command]
pub fn shutdown_status(shutdown: State<'_, Shutdown>) -> ShutdownPhase {
    shutdown.phase()
}

#[tauri::command]
pub fn shutdown_force_exit(app: AppHandle, shutdown: State<'_, Shutdown>) -> Result<(), String> {
    if shutdown.phase() != ShutdownPhase::Failed {
        return Err("Close now is available only after shutdown fails".into());
    }
    shutdown.exit_allowed.store(true, Ordering::Release);
    app.exit(0);
    Ok(())
}

pub(crate) fn request(app: &AppHandle) {
    if app.state::<Shutdown>().phase() == ShutdownPhase::Failed {
        app.state::<Shutdown>()
            .exit_allowed
            .store(true, Ordering::Release);
        app.exit(0);
        return;
    }
    if !app.state::<Shutdown>().begin() {
        return;
    }
    let services = app.state::<NativeServices>().inner().clone();
    app.state::<NativeDownloads>().cancel_all();
    let multiplayer = app.state::<NativeMultiplayer>().inner().clone();
    #[cfg(debug_assertions)]
    app.state::<NativeRefinement>().begin_shutdown();
    services.begin_shutdown();
    if let Err(error) = app.emit(SHUTDOWN_EVENT, ShutdownPhase::Closing) {
        eprintln!("Unable to show shutdown screen: {error}");
    }
    let app = app.clone();
    thread::spawn(move || {
        let (sender, receiver) = mpsc::sync_channel(1);
        #[cfg(debug_assertions)]
        let refinement = app.state::<NativeRefinement>().inner().clone();
        let database = app.state::<NativeDatabase>().inner().clone();
        thread::spawn(move || {
            if let Err(error) = tauri::async_runtime::block_on(multiplayer.close_room()) {
                eprintln!("Multiplayer shutdown failed: {error}");
            }
            #[cfg(debug_assertions)]
            refinement.wait_stopped();
            let services_result = services.shutdown().map_err(|error| error.to_string());
            let database_result = tauri::async_runtime::block_on(database.close())
                .map_err(|error| format!("Database checkpoint failed: {error}"));
            let _ = sender.send(services_result.and(database_result));
        });
        match wait_for_cleanup(receiver, SHUTDOWN_TIMEOUT) {
            Ok(()) => {
                app.state::<Shutdown>()
                    .exit_allowed
                    .store(true, Ordering::Release);
                app.exit(0);
            }
            Err(error) => {
                eprintln!("{error}");
                *app.state::<Shutdown>()
                    .phase
                    .lock()
                    .unwrap_or_else(|error| error.into_inner()) = ShutdownPhase::Failed;
                if let Err(error) = app.emit(SHUTDOWN_EVENT, ShutdownPhase::Failed) {
                    eprintln!("Unable to show shutdown failure: {error}");
                    app.state::<Shutdown>()
                        .exit_allowed
                        .store(true, Ordering::Release);
                    app.exit(1);
                }
            }
        }
    });
}

pub fn handle_event(app: &AppHandle, event: RunEvent) {
    if app.state::<Shutdown>().installing.load(Ordering::Acquire) {
        match event {
            RunEvent::WindowEvent {
                event: WindowEvent::CloseRequested { api, .. },
                ..
            } => api.prevent_close(),
            RunEvent::ExitRequested { api, .. } => api.prevent_exit(),
            _ => {}
        }
        return;
    }
    if app.state::<Shutdown>().exit_allowed.load(Ordering::Acquire) {
        return;
    }
    match event {
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::CloseRequested { api, .. },
            ..
        } => {
            api.prevent_close();
            if let Err(error) = app
                .state::<crate::windows::ApplicationWindows>()
                .request_close(&label)
            {
                tracing::error!(event="window_close_failed", %label, %error);
            }
        }
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::Destroyed,
            ..
        } => {
            app.state::<crate::windows::ApplicationWindows>()
                .closed(&label);
        }
        RunEvent::WindowEvent {
            label,
            event: WindowEvent::Moved(_) | WindowEvent::Resized(_),
            ..
        } => {
            if let Some(window) = app.get_webview_window(&label)
                && let Err(error) = app
                    .state::<crate::windows::ApplicationWindows>()
                    .capture_geometry(&window)
            {
                tracing::error!(event="window_geometry_failed", %label, %error);
            }
        }
        RunEvent::ExitRequested { api, .. } => {
            api.prevent_exit();
            if let Err(error) = app
                .state::<crate::windows::ApplicationWindows>()
                .request_close("main")
            {
                tracing::error!(event="application_close_failed", %error);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_close_requests_do_not_restart_shutdown() {
        let shutdown = Shutdown::default();
        assert!(shutdown.begin());
        assert!(!shutdown.begin());
        assert!(shutdown.phase() == ShutdownPhase::Closing);
        *shutdown.phase.lock().unwrap() = ShutdownPhase::Failed;
        assert!(!shutdown.begin());
        assert!(!shutdown.exit_allowed.load(Ordering::Acquire));
    }

    #[test]
    fn cleanup_timeout_does_not_wait_for_a_stalled_worker() {
        let (_sender, receiver) = mpsc::sync_channel(1);
        assert!(wait_for_cleanup(receiver, Duration::ZERO).is_err());
    }

    #[test]
    fn cleanup_reports_worker_failures_and_success() {
        let (sender, receiver) = mpsc::sync_channel(1);
        sender
            .send(Err("Service registry lock failed".into()))
            .unwrap();
        assert!(
            wait_for_cleanup(receiver, Duration::ZERO)
                .unwrap_err()
                .contains("Service registry lock failed")
        );
        let (sender, receiver) = mpsc::sync_channel(1);
        sender.send(Ok(())).unwrap();
        assert!(wait_for_cleanup(receiver, Duration::ZERO).is_ok());
        let (sender, receiver) = mpsc::sync_channel(1);
        drop(sender);
        assert!(wait_for_cleanup(receiver, Duration::ZERO).is_err());
    }
}
