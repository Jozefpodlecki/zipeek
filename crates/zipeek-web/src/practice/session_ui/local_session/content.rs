use std::collections::HashMap;

use yew::prelude::*;
use yew_router::prelude::Link;

use crate::app::Route;
use crate::practice::PracticeSession;
use crate::practice::history::CompletionDisposition;
use crate::practice::session_store::{ExerciseOutcome, ExerciseReadiness};
use crate::practice::session_ui::preparation::{PreparationFailure, PreparedExercise};
use crate::shared::ui::{ErrorPresentation, ErrorRecovery, ErrorState};

use super::{exercise, summary};
use super::exercise_surface::{ExerciseSurface, ExerciseSurfaceState};
use super::frame::ExerciseFrame;

#[derive(Clone, PartialEq)]
pub struct ExerciseActions {
    pub on_outcome: Callback<ExerciseOutcome>,
    pub on_retry: Callback<MouseEvent>,
    pub on_ready_change: Callback<bool>,
}

#[derive(Clone, PartialEq)]
pub struct CompletionFeedback {
    pub result: Option<Result<CompletionDisposition, String>>,
    pub retry: Callback<MouseEvent>,
}

#[function_component(SessionRestoring)]
pub fn session_restoring() -> Html {
    html! {
        <section role="status" aria-live="polite" data-component="practice-session-restoring"
            class="mx-auto flex w-full max-w-3xl flex-col items-center gap-4 rounded-2xl border border-line bg-surface/95 p-8 text-center">
            <span class="loading-spinner" aria-hidden="true" />
            <h2 class="font-semibold">{"Loading practice"}</h2>
            <p class="text-sm text-muted">{"Preparing your session..."}</p>
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct PreparationFailureViewProps {
    pub failure: PreparationFailure,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(PreparationFailureView)]
pub fn preparation_failure_view(props: &PreparationFailureViewProps) -> Html {
    let error = props.failure.error();
    let presentation = ErrorPresentation {
        title: "Could not prepare exercise".to_owned(),
        message: error.message().to_owned(),
        code: "practice-preparation",
        details: Some(error.to_string()),
        recovery: if error.can_retry() { ErrorRecovery::Retry } else { ErrorRecovery::None },
    };
    html! {
        <section data-component="practice-preparation-failure" class="mb-4 rounded-2xl border border-line bg-surface">
            <ErrorState error={presentation} on_retry={Some(props.on_retry.clone())} />
            <div class="pb-5 text-center">
                <Link<Route> to={Route::PracticeSetup} classes="underline">{"Back to Practice"}</Link<Route>>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct SessionContentProps {
    pub saved: PracticeSession,
    pub prepared: PreparedExercise,
    pub actions: ExerciseActions,
    pub completion: CompletionFeedback,
    pub on_finish_endless: Callback<MouseEvent>,
}

#[function_component(SessionContent)]
pub fn session_content(props: &SessionContentProps) -> Html {
    let saved = &props.saved;
    if saved.is_completed() {
        return summary::render(saved, &props.completion.result, &props.completion.retry);
    }
    let Some(step) = saved.current_step() else {
        return html! { <p role="alert">{"This session has no active exercise."}</p> };
    };
    let query = saved.exercise_query();
    let exercise = exercise::render_exercise(
        saved,
        &props.prepared,
        step,
        &query,
        &props.actions,
    );
    let state = match step.readiness {
        ExerciseReadiness::NeedsGeneration | ExerciseReadiness::Queued | ExerciseReadiness::Generating => ExerciseSurfaceState::Preparing,
        ExerciseReadiness::Failed(_) => ExerciseSurfaceState::Failed,
        ExerciseReadiness::Ready | ExerciseReadiness::Unavailable(_) => ExerciseSurfaceState::Ready,
    };
    let on_finish_endless = (saved.session_mode.is_endless() && saved.current > 0).then(|| props.on_finish_endless.clone());
    html! {
        <ExerciseFrame
            position={saved.current + 1}
            total={saved.steps.len()}
            endless={saved.session_mode.is_endless()}
            {on_finish_endless}
        >
            <ExerciseSurface {state}>
                {exercise}
            </ExerciseSurface>
        </ExerciseFrame>
    }
}

impl PracticeSession {
    fn exercise_query(&self) -> HashMap<String, String> {
        let mut query = self.vocabulary.clone().into_iter().collect::<HashMap<_, _>>();
        query.insert("rounds".to_owned(), "1".to_owned());
        query
    }
}
