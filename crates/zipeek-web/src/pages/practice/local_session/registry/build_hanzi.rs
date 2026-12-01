use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::pages::practice::build_hanzi::BuildHanziExercise;
use yew::prelude::*;

pub(super) struct BuildHanziDefinition;

impl ExerciseDefinition for BuildHanziDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["build-hanzi"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        html! {
            <BuildHanziExercise key={context.step.id.clone()}
                vocabulary={context.query.clone()}
                seed={context.step.instance_seed}
                on_assessed={context.binary_score_callback()} />
        }
    }
}
