use crate::services::ai::AiRuntime;
use crate::services::practice_session_store::PracticeSessionStore;

use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_browser::local_speech;
use zipeek_exercises::practice_draft::PracticeDraft;

use crate::{
    models::PracticeExerciseOptions,
    reducers::practice_setup_flow::{PracticeSetupAction, PracticeSetupFlow},
    services::{practice_launch, word_sets::UserWordSet},
};

pub(super) struct LaunchRequest {
    pub ai_client: AiRuntime,
    pub on_session_ready: Callback<String>,
    pub launching: UseStateHandle<bool>,
    pub draft: PracticeDraft,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
    pub store: PracticeSessionStore,
    pub exercise_options: PracticeExerciseOptions,
    pub debug_load_ms: u32,
    pub matching_mistake_tolerance: u8,
    pub can_start: bool,
    pub needs_tts: bool,
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

pub(super) fn start(request: LaunchRequest) -> Callback<MouseEvent> {
    let LaunchRequest {
        ai_client,
        on_session_ready,
        launching,
        draft,
        personal_sets,
        store,
        exercise_options,
        debug_load_ms,
        matching_mistake_tolerance,
        can_start,
        needs_tts,
        flow,
    } = request;
    let pending = Rc::new(Cell::new(false));
    Callback::from(move |_: MouseEvent| {
        if !can_start || *launching || pending.replace(true) {
            return;
        }
        launching.set(true);
        let on_session_ready = on_session_ready.clone();
        let launching = launching.clone();
        let ai_client = ai_client.clone();
        let draft = draft.clone();
        let personal_sets = personal_sets.clone();
        let store = store.clone();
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
                    &store,
                    exercise_options,
                    debug_load_ms,
                    matching_mistake_tolerance,
                ) {
                    Ok(id) => {
                        on_session_ready.emit(id);
                        flow.dispatch(PracticeSetupAction::StartFailed(false));
                    }
                    Err(error) => {
                        log::error!("Could not create Practice session: {error}");
                        launching.set(false);
                        flow.dispatch(PracticeSetupAction::StartFailed(true));
                    }
                }
            } else {
                launching.set(false);
                flow.dispatch(PracticeSetupAction::StartFailed(true));
            }
            pending.set(false);
        });
    })
}
