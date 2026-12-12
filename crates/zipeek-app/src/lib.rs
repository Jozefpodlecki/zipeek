use commands::file_export::ExportRegistry;
use shutdown::Shutdown;
use tauri::Builder;
use tauri_plugin_updater::Builder as TauriPluginUpdaterBuilder;
mod commands;
mod downloads;
mod setup;
mod shutdown;
mod updates;

pub fn run() {
    Builder::default()
        .plugin(TauriPluginUpdaterBuilder::new().build())
        .manage(Shutdown::default())
        .manage(ExportRegistry::default())
        .setup(setup::setup)
        .invoke_handler(commands::generate_handlers())
        .build(tauri::generate_context!())
        .expect("error while building zipeek")
        .run(shutdown::handle_event);
}
