use std::collections::HashMap;

use super::{loading_character_hunt::LoadingCharacterHunt, registry};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::Link;

use crate::{
    route::Route,
    services::practice_session_store::{
        ExerciseOutcome, ExerciseReadiness, PracticeSession, PracticeStep,
    },
};

pub(super) fn render_exercise(
    saved: &PracticeSession,
    step: &PracticeStep,
    query: &HashMap<String, String>,
    on_outcome: Callback<ExerciseOutcome>,
    on_retry: Callback<MouseEvent>,
    on_hanzi_ready_change: Callback<bool>,
) -> Html {
    let query = query.clone();
    match &step.readiness {
        ExerciseReadiness::Ready => registry::render_registered(&registry::ExerciseRenderContext {
            saved,
            step,
            query: &query,
            on_outcome: &on_outcome,
            on_retry: &on_retry,
            on_hanzi_ready_change: &on_hanzi_ready_change,
        }),
        ExerciseReadiness::Unavailable(reason) => html! {
            <p role="status" data-component="practice-exercise-unavailable" data-state="unavailable">
                {format!("{reason}. You may skip this step without recording a score.")}
            </p>
        },
        ExerciseReadiness::Failed(message) => render_generation_error(step, message, on_retry),
        ExerciseReadiness::NeedsGeneration
        | ExerciseReadiness::Queued
        | ExerciseReadiness::Generating => render_generation_status(step, &query),
    }
}

fn render_generation_error(
    step: &PracticeStep,
    message: &str,
    on_retry: Callback<MouseEvent>,
) -> Html {
    let explanation = if message.contains("model_mismatch") || message.contains("model unavailable")
    {
        "The selected AI model does not match the model loaded by the server. Refresh your AI model selection. No score was recorded."
    } else if message.contains("schema_rejected")
        || message.contains("strict image-scene JSON schema")
    {
        "The AI provider rejected the scene's structured-output request before an image could be generated. No score was recorded."
    } else if message.contains("AI request rejected")
        || message.contains("HTTP 400")
        || message.contains("HTTP 422")
    {
        "The AI provider rejected the generation request. No score was recorded."
    } else {
        "The generated exercise could not be validated or completed. No score was recorded."
    };
    html! {
        <section
            class="mx-auto w-full max-w-xl space-y-5 rounded-2xl border border-line bg-surface px-6 py-7 shadow-lg sm:px-8"
            data-component="practice-generation-error"
            data-state="failed"
            data-practice-generation-error=""
            role="alert"
        >
            <div class="flex items-start gap-3">
                <span class="mt-0.5 flex size-10 shrink-0 items-center justify-center rounded-xl bg-raised text-accent" aria-hidden="true">
                    <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="22px" height="22px" />
                </span>
                <div class="space-y-2">
                    <h2 class="text-xl font-semibold text-ink">{"We couldn't prepare this exercise"}</h2>
                    <p class="text-sm leading-6 text-muted">{explanation}</p>
                </div>
            </div>
            <div class="rounded-xl border border-line bg-raised p-4 text-sm leading-6">
                <p class="mb-1 font-semibold text-ink">{"What went wrong"}</p>
                <p class="break-words text-muted">{message}</p>
            </div>
            <div class="flex flex-wrap items-center gap-3">
                <button
                    type="button"
                    data-action="retry-practice-generation"
                    class="rounded-lg bg-brand-action px-5 py-3 text-sm font-semibold text-white hover:bg-brand-hover"
                    onclick={on_retry}
                    disabled={step.generation_attempt >= 3}
                >
                    {if step.generation_attempt >= 3 {"Retry limit reached"} else {"Generate another scene"}}
                </button>
                <Link<Route> to={Route::PracticeSetup} classes="rounded-lg border border-line bg-surface px-4 py-3 text-sm font-semibold hover:bg-raised">{"Change exercise selection"}</Link<Route>>
                <span class="text-xs text-muted">{format!("Attempt {} of 3", step.generation_attempt)}</span>
            </div>
            <details class="rounded-xl border border-line bg-surface px-4 py-3 text-xs text-muted" data-practice-error-diagnostics="">
                <summary class="cursor-pointer font-semibold text-ink">{"Technical diagnostics"}</summary>
                <dl class="mt-3 grid gap-2 break-all">
                    <div><dt class="font-semibold">{"Exercise type"}</dt><dd>{&step.exercise_id}</dd></div>
                    <div><dt class="font-semibold">{"Session step"}</dt><dd>{&step.id}</dd></div>
                    <div><dt class="font-semibold">{"Generation attempts"}</dt><dd>{step.generation_attempt.to_string()}</dd></div>
                    <div><dt class="font-semibold">{"Validation error"}</dt><dd>{message}</dd></div>
                </dl>
                <p class="mt-3">{"If this repeats, check AI Translation settings and the model's completion logs. Do not share API keys."}</p>
            </details>
        </section>
    }
}

fn render_generation_status(step: &PracticeStep, vocabulary: &HashMap<String, String>) -> Html {
    if step.exercise_id == "image-vocabulary" {
        html! { <LoadingCharacterHunt key={step.id.clone()} vocabulary={vocabulary.clone()} /> }
    } else {
        html! {
            <div
                role="status"
                aria-live="polite"
                data-practice-generation-status=""
                data-component="practice-generation-status"
                data-state="preparing"
                class="flex flex-col items-center gap-4 py-6 text-center"
            >
                <span class="loading-spinner" aria-hidden="true" />
                <div class="space-y-2">
                    <h2 class="text-xl font-semibold text-ink">{"Preparing your exercise"}</h2>
                    <p class="max-w-md text-sm leading-6 text-muted">
                        {"Creating an exercise using your selected vocabulary. This may take a while."}
                    </p>
                </div>
            </div>
        }
    }
}
