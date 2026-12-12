use crate::courses::use_material_repository;
use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::{use_database_service, use_native_image};
use crate::practice::recall_review::use_recall_review_source;
use crate::practice::session_hooks::use_practice_session_store;
use crate::practice::use_practice_repository;
use crate::settings::use_preferences_service;
use crate::speech::use_speech_service;
use yew::prelude::*;
use zipeek_services::image_generation::DEFAULT_URL;

use super::SessionLauncher;
use super::finalization::SessionFinalizer;
use super::material::MaterialResolver;
use super::preflight::CapabilityPreflight;
use super::replay::SessionReplayer;

#[hook]
fn use_preflight() -> CapabilityPreflight {
    let ai = use_ai_runtime();
    let speech = use_speech_service();
    let image = use_native_image();
    let preferences = use_preferences_service();
    let endpoint = if image.desktop_mode() {
        DEFAULT_URL.to_owned()
    } else {
        preferences.image_server_url()
    };
    CapabilityPreflight::new(ai, speech, image, endpoint)
}

#[hook]
fn use_finalizer() -> SessionFinalizer {
    let store = use_practice_session_store();
    let preferences = use_preferences_service();
    SessionFinalizer::new(store, preferences)
}

#[hook]
pub fn use_session_launcher() -> SessionLauncher {
    let preflight = use_preflight();
    let finalizer = use_finalizer();
    let recall = use_recall_review_source();
    let database = use_database_service();
    let materials = use_material_repository();
    let practice = use_practice_repository();
    SessionLauncher::new(
        preflight,
        MaterialResolver::new(recall, database, materials, practice),
        finalizer,
    )
}

#[hook]
pub fn use_session_replayer() -> SessionReplayer {
    let preflight = use_preflight();
    let finalizer = use_finalizer();
    SessionReplayer::new(preflight, finalizer)
}
