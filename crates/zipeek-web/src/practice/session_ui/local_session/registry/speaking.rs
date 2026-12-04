use crate::practice::session_store::ExerciseConfiguration;
use crate::translation::SpeakingPractice;

use super::{ExerciseDefinition, ExerciseRenderContext};
use yew::prelude::*;

pub struct SpeakingDefinition;

impl ExerciseDefinition for SpeakingDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["speaking"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let step = context.step;
        let options = match context
            .saved
            .exercise_configurations
            .get(&step.configuration_id)
        {
            Some(ExerciseConfiguration::Speaking(options)) => options.0,
            _ => return html! { <p role="alert">{"Exercise configuration missing"}</p> },
        };

        let on_finish = context.completed_callback();
        html! {
            <SpeakingPractice
                key={step.id.clone()}
                seed={step.instance_seed}
                    options={options}
                on_completed={Some(on_finish.clone())}
            />
        }
    }
}
