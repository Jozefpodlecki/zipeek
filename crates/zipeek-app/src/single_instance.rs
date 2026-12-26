use tauri::{AppHandle, Manager, Wry, plugin::TauriPlugin};
use tauri_plugin_single_instance::init;
use tracing::warn;

pub fn plugin() -> TauriPlugin<Wry> {
    init(|app, _, _| activate(app))
}

fn activate(app: &AppHandle) {
    let Some(window) = app.get_webview_window("main") else {
        warn!(
            event = "single_instance_window_unavailable",
            "Main window is not available for activation"
        );
        return;
    };

    if let Err(error) = window.unminimize() {
        warn!(%error, event = "single_instance_restore_failed", "Cannot restore main window");
    }
    if let Err(error) = window.show() {
        warn!(%error, event = "single_instance_show_failed", "Cannot show main window");
    }
    if let Err(error) = window.set_focus() {
        warn!(%error, event = "single_instance_focus_failed", "Cannot focus main window");
    }
}
