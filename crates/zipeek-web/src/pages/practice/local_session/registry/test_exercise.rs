use crate::pages::practice::local_session::test_exercise::TestExercise;
use super::{ExerciseDefinition, ExerciseRenderContext};
use yew::prelude::*;

use crate::services::practice_session_store::ExerciseConfiguration;

pub(super) struct TestExerciseDefinition;

impl ExerciseDefinition for TestExerciseDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["test-exercise"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let duration_ms = match context.saved.exercise_configurations.get("test-exercise") {
            Some(ExerciseConfiguration::TestExercise { duration_ms }) => *duration_ms,
            _ => return html! { <p role="alert">{"Invalid debug exercise configuration."}</p> },
        };
        html! {
            <TestExercise
                key={context.step.id.clone()}
                duration_ms={duration_ms}
                vocabulary={context.query.clone()}
                on_completed={context.completed_callback()}
            />
        }
    }
}
