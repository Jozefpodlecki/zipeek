#[cfg(desktop)]
use crate::{downloads, shutdown, updates};
use tauri::Wry;
use tauri::ipc::Invoke;

#[cfg(desktop)]
mod ai;
#[cfg(any(desktop, target_os = "android"))]
pub(crate) mod audio;
mod database;
mod database_resources;
#[cfg(all(desktop, debug_assertions))]
mod diagnostic_logs;
mod error;
#[cfg(desktop)]
pub mod file_export;
mod host;
#[cfg(desktop)]
mod image;
#[cfg(all(desktop, debug_assertions))]
mod lexical_sources;
#[cfg(desktop)]
mod multiplayer;
mod preferences;
#[cfg(all(desktop, debug_assertions))]
mod refinement;
#[cfg(desktop)]
mod services;
#[cfg(any(desktop, target_os = "android"))]
mod speech;
#[cfg(target_os = "android")]
mod remote_speech;
#[cfg(desktop)]
mod windows;

pub fn generate_handlers() -> impl Fn(Invoke<Wry>) -> bool + Send + Sync + 'static {
    macro_rules! handlers {
        ($($module:ident::$command:ident),* $(,)?) => {
            tauri::generate_handler![
                $($module::$command,)*
                host::load,
                preferences::preferences_read,
                preferences::preferences_update,
                database::database_open,
                database_resources::database_resource_settings,
                database_resources::save_database_resource_settings,
                database::personal_storage_info,
                database::dictionary_storage_info,
                database::database_query,
                database::database_cancel_dictionary_query,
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
    #[cfg(desktop)]
    {
        macro_rules! desktop_handlers {
            ($($module:ident::$command:ident),* $(,)?) => {
                handlers![
                    $($module::$command,)*
                    updates::update_status,
                    updates::update_check,
                    updates::update_download,
                    updates::update_install,
                    downloads::model_overview,
                    downloads::model_download,
                    downloads::model_cancel,
                    downloads::model_select,
                    downloads::apply_speech_models,
                    downloads::model_choose_existing,
                    downloads::reveal_ai_model,
                    shutdown::shutdown_status,
                    shutdown::shutdown_force_exit,
                    windows::audio_connect,
                    windows::audio_reserve,
                    windows::audio_acknowledge,
                    windows::audio_validate,
                    windows::application_window_status,
                    windows::application_recover_resources,
                    windows::application_window_open,
                    windows::practice_acquire,
                    windows::practice_can_mutate,
                    windows::practice_release,
                    windows::practice_focus,
                    windows::application_close_confirmed,
                    windows::application_close_cancel,
                    image::image_generate,
                    image::image_health,
                    speech::speech_request,
                    audio::audio_play,
                    audio::audio_stop,
                    audio::audio_pause,
                    audio::audio_resume,
                    audio::audio_status,
                    speech::reveal_speech_cache,
                    ai::ai_models,
                    ai::ai_probe,
                    ai::ai_complete,
                    services::start_service,
                    services::service_startup_enabled,
                    services::save_service_startup,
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
                    database::dictionary_wal_remove,
                    database::personal_storage_reveal,
                    database::dictionary_storage_reveal,
                ]
            };
        }
        #[cfg(debug_assertions)]
        return desktop_handlers![
            diagnostic_logs::diagnostic_logs,
            lexical_sources::lexical_sources_status,
            lexical_sources::lexical_sources_prepare_kaikki,
            lexical_sources::lexical_sources_lookup,
            lexical_sources::lexical_sources_set_remote_enabled,
            database::database_rebuild_fts,
            refinement::refinement_start,
            refinement::refinement_stop,
            refinement::refinement_status,
            refinement::refinement_worker_status,
            refinement::refinement_enqueue,
            refinement::refinement_history,
        ];
        #[cfg(not(debug_assertions))]
        return desktop_handlers![];
    }
    #[cfg(target_os = "android")]
    return handlers![
        speech::speech_request,
        remote_speech::remote_speech_pairing,
        remote_speech::remote_speech_import,
        remote_speech::remote_speech_disconnect,
        audio::audio_play,
        audio::audio_stop,
        audio::audio_pause,
        audio::audio_resume,
        audio::audio_status
    ];
    #[cfg(not(any(desktop, target_os = "android")))]
    handlers![]
}
