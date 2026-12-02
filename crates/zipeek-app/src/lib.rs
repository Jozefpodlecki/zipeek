#![allow(dead_code)]
#![allow(unused)]
#![allow(private_interfaces)]
#![allow(unused_imports)]

mod commands;
mod database;
mod downloads;
mod multiplayer;
mod services;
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
