use tauri::{AppHandle, Manager, WebviewWindow, command};
use zipeek_application::runtime::*;

use crate::windows::ApplicationWindows;

#[command]
pub fn application_window_status(
    app: AppHandle,
    window: WebviewWindow,
) -> Result<ApplicationWindowStatus, String> {
    app.state::<ApplicationWindows>().status(window.label())
}

#[command]
pub async fn application_window_open(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    app.state::<ApplicationWindows>().open(&window).await
}

#[command]
pub fn practice_acquire(
    app: AppHandle,
    window: WebviewWindow,
    id: String,
) -> Result<SessionAdmission, String> {
    let admission = app
        .state::<ApplicationWindows>()
        .acquire(window.label(), id)?;
    if admission == SessionAdmission::Conflict {
        use tauri::Emitter;
        app.emit_to(window.label(), "zipeek-practice-conflict", ())
            .map_err(|error| error.to_string())?;
    }
    Ok(admission)
}

#[command]
pub fn practice_can_mutate(
    app: AppHandle,
    window: WebviewWindow,
    id: String,
    token: Option<u64>,
) -> Result<bool, String> {
    app.state::<ApplicationWindows>()
        .can_mutate_session(window.label(), &id, token)
}

#[command]
pub fn practice_release(app: AppHandle, window: WebviewWindow, token: u64) -> Result<(), String> {
    app.state::<ApplicationWindows>()
        .release(window.label(), token)
}

#[command]
pub fn practice_focus(app: AppHandle) -> Result<(), String> {
    app.state::<ApplicationWindows>().focus_session()
}

#[command]
pub fn application_close_confirmed(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    if window.label() != "main" {
        return Err("Only the primary window can confirm application shutdown".into());
    }
    app.state::<ApplicationWindows>().close_confirmed("main")
}

#[command]
pub fn application_close_cancel(app: AppHandle) {
    app.state::<ApplicationWindows>().cancel_close();
}

#[command]
pub async fn application_recover_resources(app: AppHandle) -> Result<(), String> {
    let windows = app.state::<ApplicationWindows>().inner().clone();
    let operation = windows.maintain("resource recovery").await?;
    match app
        .state::<zipeek_native::database::NativeDatabase>()
        .open()
        .await
    {
        Ok(_) => {
            operation.finish();
            Ok(())
        }
        Err(error) => {
            let message = error.to_string();
            operation.fail(&message);
            Err(message)
        }
    }
}

#[command]
pub fn audio_connect(app: AppHandle, window: WebviewWindow) -> Result<(), String> {
    app.state::<ApplicationWindows>()
        .connect_audio(window.label())
}
#[command]
pub async fn audio_reserve(app: AppHandle, window: WebviewWindow) -> Result<Option<u64>, String> {
    app.state::<ApplicationWindows>()
        .reserve_audio(window.label())
        .await
}
#[command]
pub fn audio_acknowledge(
    app: AppHandle,
    window: WebviewWindow,
    sequence: u64,
) -> Result<(), String> {
    app.state::<ApplicationWindows>()
        .acknowledge_audio(window.label(), sequence)
}
#[command]
pub fn audio_validate(
    app: AppHandle,
    window: WebviewWindow,
    sequence: u64,
) -> Result<bool, String> {
    app.state::<ApplicationWindows>()
        .audio_is_current(window.label(), sequence)
}
