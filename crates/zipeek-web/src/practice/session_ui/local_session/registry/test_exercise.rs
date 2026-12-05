use super::ExerciseRenderContext;
use crate::practice::session_ui::local_session::test_exercise::TestExercise;
use yew::prelude::*;

use crate::practice::session_store::ExerciseConfiguration;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let duration_ms = match context.saved.exercise_configurations.get("test-exercise") {
        Some(ExerciseConfiguration::TestExercise(options)) => options.duration_ms,
        _ => return html! { <p role="alert">{"Invalid debug exercise configuration."}</p> },
    };
    html! {
        <TestExercise
            key={context.step.id.clone()}
            duration_ms={duration_ms}
            vocabulary={context.vocabulary_query()}
            on_completed={context.completed_callback()}
        />
    }
}
