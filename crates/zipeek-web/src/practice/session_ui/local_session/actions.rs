use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::practice::session_store::{PracticeSessionStore};
use zipeek_application::practice::session::{ExerciseReadiness};
use zipeek_pedagogy::learning::assessment::{ExerciseOutcome};

use super::{
    persistence,
    state::{SessionAction, SessionState},
};

pub fn finish_endless(
    session: UseReducerHandle<SessionState>,
    store: PracticeSessionStore,
) -> Callback<MouseEvent> {
    Callback::from(move |_: MouseEvent| {
        let Some(Ok(current)) = &session.snapshot else {
            return;
        };
        let identity = session.operation(current);
        let current = current.clone();
        let store = store.clone();
        let session = session.clone();
        spawn_local(async move {
            let result = persistence::finish_endless(&store, &current).await;
            session.dispatch(SessionAction::Applied { identity, result });
        });
    })
}

pub struct StepCommands {
    pub on_outcome: Callback<ExerciseOutcome>,
    pub on_retry: Callback<MouseEvent>,
}

pub fn step_callbacks(
    session: UseReducerHandle<SessionState>,
    store: PracticeSessionStore,
    step_id: String,
) -> StepCommands {
    let on_advance = {
        let session = session.clone();
        let store = store.clone();
        let step_id = step_id.clone();
        Callback::from(move |outcome: ExerciseOutcome| {
            let Some(Ok(current)) = &session.snapshot else {
                return;
            };
            if !persistence::is_current_step(current, &step_id) {
                return;
            }
            let identity = session.operation(current);
            let current = current.clone();
            let store = store.clone();
            let session = session.clone();
            let step_id = step_id.clone();
            spawn_local(async move {
                let result = persistence::complete_step(&store, &current, &step_id, outcome).await;
                session.dispatch(SessionAction::Applied { identity, result });
            });
        })
    };
    let on_retry = Callback::from(move |_: MouseEvent| {
        let Some(Ok(current)) = &session.snapshot else {
            return;
        };
        if !persistence::is_current_step(current, &step_id) {
            return;
        }
        let identity = session.operation(current);
        let current = current.clone();
        let session = session.clone();
        let store = store.clone();
        let step_id = step_id.clone();
        spawn_local(async move {
            let result = match current.current_step() {
                Some(step)
                    if step.exercise_id == "image-vocabulary"
                        && matches!(&step.readiness, ExerciseReadiness::Ready) =>
                {
                    persistence::regenerate_image(&store, &current, &step_id).await
                }
                _ => persistence::retry_generation(&store, &current, &step_id).await,
            };
            session.dispatch(SessionAction::Applied { identity, result });
        });
    });
    StepCommands {
        on_outcome: on_advance,
        on_retry,
    }
}
