use std::collections::HashMap;

use yew::prelude::*;

use crate::practice::session_ui::session_unavailable::SessionUnavailable;
use crate::practice::history::CompletionDisposition;
use crate::practice::session_store::ExerciseReadiness;
use crate::practice::session_store::PracticeSessionStore;

use super::{
    actions, exercise,
    exercise_surface::{ExerciseSurface, ExerciseSurfaceState},
    progress::HanziCompletionPreview,
    state::SessionState,
    summary,
};

#[function_component(SessionRestoring)]
fn session_restoring() -> Html {
    html! {
        <section
            role="status"
            aria-live="polite"
            data-component="practice-session-restoring"
            class="mx-auto flex min-h-[34rem] w-full max-w-3xl flex-col items-center justify-center gap-4 rounded-2xl border border-line bg-surface/95 p-8 text-center"
        >
            <span class="loading-spinner" aria-hidden="true" />
            <h2 class="font-semibold">{"Loading practice"}</h2>
            <p class="text-sm text-muted">{"Preparing your session…"}</p>
        </section>
    }
}

pub(super) fn render_content(
    session: &UseReducerHandle<SessionState>,
    store: &PracticeSessionStore,
    hanzi_ready_preview: &UseStateHandle<Option<HanziCompletionPreview>>,
    history_result: &Option<Result<CompletionDisposition, String>>,
    retry_history: &Callback<MouseEvent>,
    retry_restore: &Callback<MouseEvent>,
) -> Html {
    match &session.snapshot {
        None => html! { <SessionRestoring /> },
        Some(Err(error)) => html! {
            <SessionUnavailable error={error.clone()} on_retry={retry_restore.clone()} />
        },
        Some(Ok(saved)) if saved.is_completed() => {
            summary::render(saved, history_result, retry_history)
        }
        Some(Ok(saved)) => {
            let step = saved
                .current_step()
                .expect("incomplete validated session must have an active step");
            let mut query = saved
                .vocabulary
                .iter()
                .map(|(key, value)| (key.clone(), value.clone()))
                .collect::<HashMap<_, _>>();
            query.insert("rounds".to_owned(), "1".to_owned());
            let on_hanzi_ready_change = {
                let hanzi_ready_preview = (*hanzi_ready_preview).clone();
                let step_id = step.id.clone();
                Callback::from(move |ready: bool| {
                    let next = Some(HanziCompletionPreview {
                        step_id: step_id.clone(),
                        ready,
                    });
                    if *hanzi_ready_preview != next {
                        hanzi_ready_preview.set(next);
                    }
                })
            };
            let (on_advance, on_retry) = actions::step_callbacks(
                (*session).clone(), store.clone(), step.id.clone(),
            );
            let exercise_content = exercise::render_exercise(
                saved,
                step,
                &query,
                on_advance,
                on_retry,
                on_hanzi_ready_change,
            );
            let surface_state = match &step.readiness {
                ExerciseReadiness::NeedsGeneration
                | ExerciseReadiness::Queued
                | ExerciseReadiness::Generating => ExerciseSurfaceState::Preparing,
                ExerciseReadiness::Failed(_) => ExerciseSurfaceState::Failed,
                _ => ExerciseSurfaceState::Ready,
            };
            html! {
                <ExerciseSurface key={step.id.clone()} state={surface_state} session_id={saved.id.clone()}>
                    {exercise_content}
                </ExerciseSurface>
            }
        }
    }
}
