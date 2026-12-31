#[cfg(desktop)]
use commands::file_export::ExportRegistry;
use readiness::HostReadiness;
#[cfg(desktop)]
use shutdown::Shutdown;
use tauri::Builder;
#[cfg(desktop)]
use tauri_plugin_updater::Builder as TauriPluginUpdaterBuilder;
#[cfg(target_os = "android")]
mod android;
mod commands;
#[cfg(desktop)]
mod downloads;
#[cfg(desktop)]
mod history_retention;
mod readiness;
#[cfg(target_os = "android")]
mod remote_speech;
#[cfg(desktop)]
mod service_startup;
mod setup;
#[cfg(desktop)]
mod shutdown;
#[cfg(all(desktop, not(debug_assertions)))]
mod single_instance;
#[cfg(all(desktop, debug_assertions))]
use tauri_plugin_single_instance as _;
#[cfg(desktop)]
mod updates;
#[cfg(desktop)]
mod windows;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = Builder::default();
    #[cfg(all(desktop, not(debug_assertions)))]
    let builder = builder.plugin(single_instance::plugin());
    let builder = builder
        .manage(HostReadiness::default())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_dialog::init());
    #[cfg(desktop)]
    let builder = builder
        .plugin(TauriPluginUpdaterBuilder::new().build())
        .manage(Shutdown::default())
        .manage(ExportRegistry::default());
    #[cfg(any(desktop, target_os = "android"))]
    let builder = builder.manage(commands::audio::NativeAudio::default());
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri_plugin_fs::init()).plugin(remote_speech::plugin());
    let app = builder
        .setup(setup::setup)
        .invoke_handler(commands::generate_handlers())
        .build(tauri::generate_context!())
        .expect("error while building zipeek");
    #[cfg(desktop)]
    app.run(shutdown::handle_event);
    #[cfg(target_os = "android")]
    app.run(android::handle_event);
    #[cfg(not(any(desktop, target_os = "android")))]
    app.run(|_, _| {});
}
