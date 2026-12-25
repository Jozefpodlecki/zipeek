use std::rc::Rc;

use yew::prelude::*;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use yew_router::prelude::*;

use crate::app::Route;
use crate::practice::session_ui::preparation::*;
use crate::shared::ui::*;
use zipeek_application::practice::session::CompletionDisposition;
use zipeek_application::practice::session::ExerciseReadiness;
use zipeek_application::practice::session::PracticeSession;
use zipeek_pedagogy::learning::assessment::ExerciseOutcome;

use super::exercise_surface::*;
use super::frame::*;
use super::replay::ReplayControl;
use super::{exercise, summary};

#[derive(Clone, PartialEq)]
pub struct ExerciseActions {
    pub on_outcome: Callback<ExerciseOutcome>,
    pub on_retry: Callback<MouseEvent>,
    pub on_ready_change: Callback<bool>,
}

#[derive(Clone, PartialEq)]
pub struct CompletionFeedback {
    pub replay: ReplayControl,
    pub result: Option<Result<CompletionDisposition, String>>,
    pub retry: Callback<MouseEvent>,
}

#[function_component(SessionRestoring)]
pub fn session_restoring() -> Html {
    html! {
        <section
            role="status"
            aria-live="polite"
            data-component="practice-session-restoring"
            class="mx-auto flex w-full max-w-3xl min-h-[min(40dvh,22rem)] flex-col items-center justify-center gap-4 rounded-2xl border border-line bg-surface/95 p-8 text-center"
        >
            <span
                class="loading-spinner"
                aria-hidden="true"
            />
            <span class="sr-only">{"Preparing practice"}</span>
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
        recovery: if error.can_retry() {
            ErrorRecovery::Retry
        } else {
            ErrorRecovery::None
        },
    };
    html! {
        <section
            data-component="practice-preparation-failure"
            class="mb-4 rounded-2xl border border-line bg-surface"
        >
            <ErrorState
                error={presentation}
                on_retry={Some(props.on_retry.clone())}
            />
            <div class="pb-5 text-center">
                <Link<Route> to={Route::PracticeSetup} classes="underline">{"Back to Practice"}</Link<Route>>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
pub struct SessionContentProps {
    pub saved: Rc<PracticeSession>,
    pub prepared: PreparedExercise,
    #[prop_or_default]
    pub contextual_image: Option<String>,
    pub actions: ExerciseActions,
    pub completion: CompletionFeedback,
}

#[function_component(SessionContent)]
pub fn session_content(props: &SessionContentProps) -> Html {
    let database = use_dictionary().database().expect("Ready dictionary required");
    let saved = &props.saved;
    if saved.is_completed() {
        return summary::render(saved, &props.completion);
    }
    let Some(step) = saved.current_step() else {
        return html! { <p role="alert">{"This session has no active exercise."}</p> };
    };
    let exercise = exercise::render_exercise(
        &database,
        saved,
        &props.prepared,
        step,
        &props.actions,
        props.contextual_image.as_deref(),
    );
    let state = match step.readiness {
        ExerciseReadiness::NeedsGeneration
        | ExerciseReadiness::Queued
        | ExerciseReadiness::Generating => ExerciseSurfaceState::Preparing,
        ExerciseReadiness::Failed(_) => ExerciseSurfaceState::Failed,
        ExerciseReadiness::Ready | ExerciseReadiness::Unavailable(_) => ExerciseSurfaceState::Ready,
    };
    html! {
        <ExerciseFrame
            position={ExercisePosition::from_session(saved)}
        >
            <ExerciseSurface {state}>
                {exercise}
            </ExerciseSurface>
        </ExerciseFrame>
    }
}
