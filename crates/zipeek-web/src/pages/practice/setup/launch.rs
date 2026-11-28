use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_router::prelude::Navigator;
use zipeek_browser::local_speech;
use zipeek_exercises::practice_draft::PracticeDraft;

use crate::{
    models::PracticeExerciseOptions,
    reducers::practice_setup_flow::{PracticeSetupAction, PracticeSetupFlow},
    route::Route,
    services::{practice_launch, word_sets::UserWordSet},
};

pub(super) struct LaunchRequest {
    pub ai_client: crate::services::ai::AiRuntime,
    pub navigator: Navigator,
    pub draft: PracticeDraft,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
    pub storage: web_sys::Storage,
    pub notifications: crate::services::notifications::Notifications,
    pub exercise_options: PracticeExerciseOptions,
    pub debug_load_ms: u32,
    pub can_start: bool,
    pub needs_tts: bool,
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

pub(super) fn start(request: LaunchRequest) -> Callback<MouseEvent> {
    let LaunchRequest { ai_client, navigator, draft, personal_sets, storage, notifications, exercise_options, debug_load_ms, can_start, needs_tts, flow } = request;
    let pending = Rc::new(Cell::new(false));
    Callback::from(move |_: MouseEvent| {
        if !can_start || pending.replace(true) {
            return;
        }
        let navigator = navigator.clone();
        let ai_client = ai_client.clone();
        let draft = draft.clone();
        let personal_sets = personal_sets.clone();
        let storage = storage.clone();
        let notifications = notifications.clone();
        let flow = flow.clone();
        let pending = pending.clone();
        spawn_local(async move {
            let speech_ready = if needs_tts {
                match local_speech::service_capabilities().await {
                    Ok(capabilities) if capabilities.synthesis => true,
                    Ok(_) => {
                        log::error!("Local speech server has no available TTS engine");
                        false
                    }
                    Err(error) => {
                        log::error!("Local speech TTS preflight failed: {error:?}");
                        false
                    }
                }
            } else {
                true
            };
            if speech_ready {
                match practice_launch::create_session(
                    &ai_client,
                    &draft,
                    &personal_sets,
                    &storage,
                    &notifications,
                    exercise_options,
                    debug_load_ms,
                ) {
                    Ok(id) => {
                        navigator.push(&Route::LocalPracticeSession { id });
                        flow.dispatch(PracticeSetupAction::StartFailed(false));
                    }
                    Err(error) => {
                        log::error!("Could not create Practice session: {error}");
                        flow.dispatch(PracticeSetupAction::StartFailed(true));
                    }
                }
            } else {
                flow.dispatch(PracticeSetupAction::StartFailed(true));
            }
            pending.set(false);
        });
    })
}
