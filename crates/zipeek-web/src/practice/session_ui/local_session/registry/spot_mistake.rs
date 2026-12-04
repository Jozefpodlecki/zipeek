use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::session_ui::spot_mistake::SpotMistake;
use yew::prelude::*;

pub struct SpotMistakeDefinition;

impl ExerciseDefinition for SpotMistakeDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["spot-mistake"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let step = context.step;
        let options = match context
            .saved
            .exercise_configurations
            .get(&step.configuration_id)
        {
            Some(ExerciseConfiguration::SpotMistake(options)) => options.0,
            _ => return html! { <p role="alert">{"Exercise configuration missing"}</p> },
        };

        let on_finish = context.completed_callback();
        let on_assessed = context.assessment_callback();
        html! {
            <SpotMistake
                key={step.id.clone()}
                seed={step.instance_seed}
                    options={options}
                on_completed={on_finish.clone()}
                on_assessed={Some(on_assessed)}
            />
        }
    }
}
