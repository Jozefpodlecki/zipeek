use yew::prelude::*;
use zipeek_services::dictionary::Database;

use crate::practice::session_ui::preparation::PreparedExercise;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_application::practice::session::*;

use super::content::ExerciseActions;
use super::generation_error::GenerationErrorView;
use super::loading_character_hunt::LoadingCharacterHunt;
use super::registry::*;

pub fn render_exercise(
    database: &Database,
    saved: &PracticeSession,
    prepared: &PreparedExercise,
    step: &PracticeStep,
    actions: &ExerciseActions,
    contextual_image: Option<&str>,
) -> Html {
    let context = ExerciseRenderContext {
        database,
        saved,
        step,
        on_outcome: &actions.on_outcome,
        on_retry: &actions.on_retry,
        on_ready_change: &actions.on_ready_change,
        contextual_image,
    };
    match &step.readiness {
        ExerciseReadiness::Ready => render_registered(&context, prepared),
        ExerciseReadiness::Unavailable(reason) => html! {
            <p
                role="status"
                data-component="practice-exercise-unavailable"
                data-state="unavailable"
            >
                {format!("{reason}. You may skip this step without recording a score.")}
            </p>
        },
        ExerciseReadiness::Failed(failure) => html! {
            <GenerationErrorView
                key={format!("{}:{}", step.id, step.generation_attempt)}
                failure={failure.clone()}
                exercise_id={step.exercise_id.clone()}
                session_id={saved.id.to_string()}
                position={if saved.session_mode.is_endless() { (saved.current + 1).to_string() } else { format!("{} / {}", saved.current + 1, saved.steps.len()) }}
                attempt={step.generation_attempt}
                settings={saved.exercise_configurations.get(&step.configuration_id).and_then(ExerciseConfiguration::narrative_settings)}
                on_retry={actions.on_retry.clone()}
            />
        },
        ExerciseReadiness::NeedsGeneration
        | ExerciseReadiness::Queued
        | ExerciseReadiness::Generating => render_generation_status(&context),
    }
}

fn render_generation_status(context: &ExerciseRenderContext<'_>) -> Html {
    let step = context.step;
    if matches!(
        context
            .saved
            .exercise_configurations
            .get(&step.configuration_id),
        Some(ExerciseConfiguration::ImageVocabulary(_))
    ) {
        html! {
            <LoadingCharacterHunt
                key={step.id.clone()}
                vocabulary={context.vocabulary_query()}
            />
        }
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
                <span
                    class="loading-spinner"
                    aria-hidden="true"
                />
                <div class="space-y-2">
                    <h2 class="text-xl font-semibold text-ink">{"Preparing your exercise"}</h2>
                </div>
            </div>
        }
    }
}
