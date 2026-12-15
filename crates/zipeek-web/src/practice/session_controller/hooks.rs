use super::SessionLaunchSpec;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use crate::courses::use_material_repository;
use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::{use_database_service, use_native_image};
use crate::practice::recall_review::use_recall_review_source;
use crate::practice::session_hooks::use_practice_session_store;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use crate::settings::use_preferences_service;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use crate::word_sets::UserWordSet;
use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::{hook, use_effect_with, use_state_eq};
use zipeek_application::practice::{MaterialResolution, PracticeExerciseOptions};
use zipeek_exercises::practice_draft::{PracticeDraft, SessionLength};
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
pub fn use_material_resolver() -> MaterialResolver {
    let recall = use_recall_review_source();
    let database = use_database_service();
    let materials = use_material_repository();
    let practice = use_practice_repository();
    MaterialResolver::new(recall, database, materials, practice)
}

#[hook]
pub fn use_session_launcher() -> SessionLauncher {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let preflight = use_preflight();
    let finalizer = use_finalizer();
    let resolver = use_material_resolver();
    SessionLauncher::new(database, preflight, resolver, finalizer)
}

#[hook]
pub fn use_session_replayer() -> SessionReplayer {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let preflight = use_preflight();
    let finalizer = use_finalizer();
    SessionReplayer::new(database, preflight, finalizer)
}

#[derive(Clone, PartialEq)]
pub struct MaterialInspection {
    pub draft: PracticeDraft,
    pub options: PracticeExerciseOptions,
    pub sets: Result<Vec<UserWordSet>, String>,
    pub matching_tolerance: u8,
    pub debug_load_ms: u32,
    pub review_count: Option<usize>,
}

#[hook]
pub fn use_material_resolution(
    input: MaterialInspection,
) -> Option<Result<MaterialResolution, String>> {
    let mut input = input;
    // Inspection uses neither the round count nor the fixed/endless schedule.
    // Do not normalize invalid lengths. Launch still validates the real draft.
    let valid_endless = matches!(&input.draft.length, SessionLength::Endless)
        && (input.draft.supports_endless_session() || input.draft.translation_session_only());
    if input.draft.length.resumable_rounds().is_some() || valid_endless {
        input.draft.length = SessionLength::Fixed(5);
    }
    let resolver = use_material_resolver();
    let database = use_dictionary().database().expect("Ready dictionary required");
    let state = use_state_eq(|| None::<((MaterialInspection, zipeek_services::dictionary::Database), Result<MaterialResolution, String>)>);
    let identity = (input, database);
    {
        let state = state.clone();
        use_effect_with(identity.clone(), move |identity| {
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let identity = (*identity).clone();
            let timer = Timeout::new(250, move || {
                spawn_local(async move {
                    let (input, database) = &identity;
                    let result = match SessionLaunchSpec::new(
                        input.draft.clone(),
                        &input.sets,
                        input.options,
                        input.matching_tolerance,
                        input.debug_load_ms,
                    ).and_then(|spec| {
                        spec.validate_catalogue(database)?;
                        Ok(spec)
                    }) {
                        Ok(spec) => match spec.request().requirements(database.exercise_definitions()) {
                            Ok(requirements) => resolver.inspect(&spec, &requirements).await.map_err(|error| error.to_string()),
                            Err(error) => Err(error.to_string()),
                        },
                        Err(error) => Err(error.to_string()),
                    };
                    if pending.get() {
                        state.set(Some((identity, result)));
                    }
                })
            });
            move || {
                live.set(false);
                drop(timer);
            }
        });
    }
    state
        .as_ref()
        .filter(|(previous, _)| *previous == identity)
        .map(|(_, result)| result.clone())
}
