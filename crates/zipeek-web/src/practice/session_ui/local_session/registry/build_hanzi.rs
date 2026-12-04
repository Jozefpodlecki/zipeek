use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::session_ui::build_hanzi::BuildHanziExercise;
use yew::prelude::*;

pub struct BuildHanziDefinition;

impl ExerciseDefinition for BuildHanziDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["build-hanzi"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let Some(ExerciseConfiguration::BuildHanzi(options)) = context
            .saved
            .exercise_configurations
            .get(&context.step.configuration_id)
        else {
            return html! { <p role="alert">{"Build Hanzi configuration missing"}</p> };
        };
        html! {
            <BuildHanziExercise key={context.step.id.clone()}
                options={*options}
                vocabulary={context.query.clone()}
                seed={context.step.instance_seed}
                on_assessed={context.binary_score_callback()} />
        }
    }
}
