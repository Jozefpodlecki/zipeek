use crate::shutdown;
use tauri::Wry;
use tauri::ipc::Invoke;

mod ai;
mod database;
#[cfg(debug_assertions)]
mod diagnostic_logs;
mod error;
pub mod file_export;
mod image;
#[cfg(debug_assertions)]
mod lexical_sources;
mod multiplayer;
#[cfg(debug_assertions)]
mod refinement;
mod services;
mod speech;

pub fn generate_handlers() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    macro_rules! handlers {
        ($($module:ident::$command:ident),* $(,)?) => {
    tauri::generate_handler![
        $($module::$command,)*
        crate::updates::update_status,
        crate::updates::update_check,
        crate::updates::update_download,
        crate::updates::update_install,
        crate::downloads::model_overview,
        crate::downloads::model_download,
        crate::downloads::model_cancel,
        crate::downloads::model_select,
        crate::downloads::model_choose_existing,
        crate::downloads::reveal_ai_model,
        shutdown::shutdown_status,
        shutdown::shutdown_force_exit,
        image::image_generate,
        image::image_health,
        speech::speech_request,
        ai::ai_models,
        ai::ai_probe,
        ai::ai_complete,
        services::start_service,
        services::stop_service,
        services::service_status,
        multiplayer::multiplayer_prepare_room,
        multiplayer::multiplayer_close_room,
        multiplayer::multiplayer_room_status,
        multiplayer::multiplayer_discover_rooms,
        multiplayer::multiplayer_join_room,
        file_export::export_file,
        file_export::export_dictionary_query,
        file_export::reveal_export,
        database::database_open,
        database::personal_storage_info,
        database::personal_storage_reveal,
        database::dictionary_storage_info,
        database::dictionary_storage_reveal,
        database::database_query,
        database::history_commit,
        database::import_simulation_batch,
        database::history_rows,
        database::learning_query,
        database::save_analysis_checkpoints,
        database::refresh_material_progress,
        database::history_erase,
        database::learning_progress_erase,
        database::learning_database_export,
        database::read_word_sets,
        database::replace_word_sets,
        database::sentence_bank_query,
        database::material_acquisitions,
        database::sentence_bank_mutate,
        database::personal_data_reset,
    ]
        };
    }
    #[cfg(debug_assertions)]
    {
        handlers![
            diagnostic_logs::diagnostic_logs,
            lexical_sources::lexical_sources_status,
            lexical_sources::lexical_sources_prepare_kaikki,
            lexical_sources::lexical_sources_lookup,
            lexical_sources::lexical_sources_set_baidu_mode,
            database::database_rebuild_fts,
            refinement::refinement_start,
            refinement::refinement_stop,
            refinement::refinement_status,
            refinement::refinement_worker_status,
            refinement::refinement_enqueue,
            refinement::refinement_history,
        ]
    }
    #[cfg(not(debug_assertions))]
    {
        handlers![]
    }
}
