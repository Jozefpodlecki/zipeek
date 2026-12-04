use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::practice_draft::PracticeDraft;

use crate::practice::options::PracticeExerciseOptions;
use crate::practice::session_controller::{SessionController, SessionLaunchRequest};
use crate::practice::state::setup_flow::PracticeSetupAction;
use crate::practice::state::setup_flow::PracticeSetupFlow;
use crate::word_sets::UserWordSet;

pub struct LaunchRequest {
    pub controller: SessionController,
    pub on_session_ready: Callback<String>,
    pub launching: UseStateHandle<bool>,
    pub draft: PracticeDraft,
    pub personal_sets: Result<Vec<UserWordSet>, String>,
    pub exercise_options: PracticeExerciseOptions,
    pub debug_load_ms: u32,
    pub matching_mistake_tolerance: u8,
    pub can_start: bool,
    pub needs_tts: bool,
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

pub fn start(request: LaunchRequest) -> Callback<MouseEvent> {
    let LaunchRequest {
        controller,
        on_session_ready,
        launching,
        draft,
        personal_sets,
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
        let controller = controller.clone();
        let draft = draft.clone();
        let personal_sets = personal_sets.clone();
        let flow = flow.clone();
        let pending = pending.clone();
        spawn_local(async move {
            let result = controller
                .launch(SessionLaunchRequest {
                    draft: &draft,
                    sets: &personal_sets,
                    exercise_options,
                    debug_load_ms,
                    matching_mistake_tolerance,
                    needs_tts,
                })
                .await;
            match result {
                Ok(id) => {
                    on_session_ready.emit(id);
                    flow.dispatch(PracticeSetupAction::StartFailed(None));
                }
                Err(error) => {
                    log::error!("Could not create Practice session: {error}");
                    launching.set(false);
                    flow.dispatch(PracticeSetupAction::StartFailed(Some(error.to_string())));
                }
            }
            pending.set(false);
        });
    })
}
