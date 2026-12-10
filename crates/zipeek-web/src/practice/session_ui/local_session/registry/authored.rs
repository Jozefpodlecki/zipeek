use super::ExerciseRenderContext;
use crate::practice::session_ui::authored_exercises::AuthoredExercise;
use yew::prelude::*;
use zipeek_application::practice::ExerciseConfiguration;
use zipeek_exercises::authored::AuthoredExerciseMode;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let step = context.step;
    let (options, mode) = match context
        .saved
        .exercise_configurations
        .get(&step.configuration_id)
    {
        Some(ExerciseConfiguration::FillBlank(options)) => {
            (options.0, AuthoredExerciseMode::FillBlank)
        }
        Some(ExerciseConfiguration::AudioDictation(options)) => {
            (options.0, AuthoredExerciseMode::AudioDictation)
        }
        _ => return html! { <p role="alert">{"Exercise configuration missing"}</p> },
    };

    let on_finish = context.completed_callback();
    let on_assessed = context.assessment_callback();
    html! {
        <AuthoredExercise
            key={step.id.clone()}
            mode={mode}
            seed={step.instance_seed}
            options={options}
            on_completed={on_finish}
            on_assessed={Some(on_assessed)}
        />
    }
}
