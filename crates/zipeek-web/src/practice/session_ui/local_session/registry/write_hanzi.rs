use crate::practice::session_store::ExerciseConfiguration;

use super::ExerciseRenderContext;
use crate::practice::session_ui::write_hanzi_exercise::WriteHanziExercise;
use yew::prelude::*;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let saved = context.saved;
    let step = context.step;
    let query = context.vocabulary_query();
    let on_finish = context.assessment_callback();
    let on_hanzi_ready_change = context.on_hanzi_ready_change.clone();
    let Some(options) = saved
        .exercise_configurations
        .get(&step.configuration_id)
        .and_then(|config| match config {
            ExerciseConfiguration::WriteHanzi(options) => Some(*options),
            _ => None,
        })
    else {
        return html! { <p role="alert">{"Write Hanzi configuration is missing or invalid."}</p> };
    };
    html! {
        <WriteHanziExercise
            key={step.id.clone()}
            options={options}
            vocabulary={query}
            seed={step.instance_seed}
            on_completed={on_finish}
            on_ready_change={on_hanzi_ready_change}
        />
    }
}
