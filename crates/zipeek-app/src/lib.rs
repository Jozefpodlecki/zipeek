mod commands;
mod downloads;
mod setup;
mod shutdown;
mod updates;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(shutdown::Shutdown::default())
        .manage(commands::file_export::ExportRegistry::default())
        .setup(setup::setup)
        .invoke_handler(commands::generate_handlers())
        .build(tauri::generate_context!())
        .expect("error while building zipeek")
        .run(shutdown::handle_event);
}
