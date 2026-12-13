#[cfg(desktop)]
use std::process::Command;
use tauri::{AppHandle, State};
#[cfg(desktop)]
use tauri_plugin_dialog::DialogExt;
use zipeek_native::downloads::{
    ModelOverview, NativeDownloads,
    catalog::ModelSlot,
    error::{DownloadError, Result},
};

#[tauri::command]
pub async fn model_overview(downloads: State<'_, NativeDownloads>) -> Result<ModelOverview> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || downloads.overview())
        .await
        .map_err(|e| DownloadError::Io(e.to_string()))?
}

#[tauri::command]
pub fn model_download(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    downloads.start(&id, tauri::async_runtime::handle().inner())
}

#[tauri::command]
pub fn model_cancel(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    downloads.cancel(&id)
}

#[tauri::command]
pub async fn model_select(id: String, downloads: State<'_, NativeDownloads>) -> Result<()> {
    let downloads = downloads.inner().clone();
    tauri::async_runtime::spawn_blocking(move || downloads.select(&id))
        .await
        .map_err(|e| DownloadError::Io(e.to_string()))?
}

#[tauri::command]
pub async fn model_choose_existing(
    app: AppHandle,
    slot: ModelSlot,
    downloads: State<'_, NativeDownloads>,
) -> Result<()> {
    #[cfg(desktop)]
    {
        let downloads = downloads.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            let dialog = app.dialog().file().set_title("Choose existing local model");
            let selected = match slot {
                ModelSlot::Image => dialog.blocking_pick_folder(),
                ModelSlot::Ai => dialog
                    .add_filter("GGUF model", &["gguf"])
                    .blocking_pick_file(),
                _ => dialog
                    .add_filter("Safetensors model", &["safetensors"])
                    .blocking_pick_file(),
            };
            if let Some(selected) = selected {
                let path = selected.into_path().map_err(|error| {
                    DownloadError::Invalid(format!(
                        "Model requires a local filesystem path: {error}"
                    ))
                })?;
                downloads.external(slot, path)?;
            }
            Ok(())
        })
        .await
        .map_err(|error| DownloadError::Io(error.to_string()))?
    }
    #[cfg(not(desktop))]
    {
        let _ = (app, slot, downloads);
        Err(DownloadError::Invalid(
            "Local model selection is supported only on desktop".into(),
        ))
    }
}

#[tauri::command]
pub async fn reveal_ai_model(downloads: State<'_, NativeDownloads>) -> Result<()> {
    #[cfg(desktop)]
    {
        let downloads = downloads.inner().clone();
        tauri::async_runtime::spawn_blocking(move || {
            let path = downloads.resolved_ai_path()?;
            let path = path.as_path();

            #[cfg(target_os = "windows")]
            let result = Command::new("explorer.exe")
                .arg("/select,")
                .arg(path)
                .spawn();
            #[cfg(target_os = "macos")]
            let result = Command::new("open").arg("-R").arg(path).spawn();
            #[cfg(not(any(target_os = "windows", target_os = "macos")))]
            let result = Command::new("xdg-open")
                .arg(path.parent().ok_or_else(|| {
                    DownloadError::Invalid("Model directory unavailable".into())
                })?)
                .spawn();
            result
                .map(|_| ())
                .map_err(|error| DownloadError::Io(error.to_string()))
        })
        .await
        .map_err(|error| DownloadError::Io(error.to_string()))?
    }
    #[cfg(not(desktop))]
    {
        let _ = downloads;
        Err(DownloadError::Invalid(
            "Local model reveal is supported only on desktop".into(),
        ))
    }
}
