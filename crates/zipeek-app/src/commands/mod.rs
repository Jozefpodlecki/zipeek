use crate::shutdown;

mod ai;
mod database;
mod error;
mod image;
mod multiplayer;
mod services;
mod speech;

pub fn generate_handlers() -> impl Fn(tauri::ipc::Invoke<tauri::Wry>) -> bool + Send + Sync + 'static
{
    tauri::generate_handler![
        shutdown::shutdown_status,
        shutdown::shutdown_force_exit,
        image::image_generate,
        image::image_health,
        speech::speech_request,
        ai::ai_models,
        ai::ai_complete,
        services::start_service,
        services::stop_service,
        services::service_status,
        multiplayer::multiplayer_prepare_room,
        multiplayer::multiplayer_close_room,
        multiplayer::multiplayer_room_status,
        multiplayer::multiplayer_discover_rooms,
        multiplayer::multiplayer_join_room,
        database::database_open,
        database::personal_storage_info,
        database::personal_storage_reveal,
        database::database_query,
        database::history_commit,
        database::history_rows,
        database::learning_query,
        database::history_erase,
        database::personal_data_reset,
    ]
}

