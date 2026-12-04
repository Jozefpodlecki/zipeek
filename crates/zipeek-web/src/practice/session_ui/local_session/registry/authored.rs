use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::practice::session_store::ExerciseConfiguration;
use crate::practice::session_ui::authored_exercises::AuthoredExercise;
use crate::practice::session_ui::authored_exercises::AuthoredExerciseMode;
use yew::prelude::*;

pub struct AuthoredDefinition;

impl ExerciseDefinition for AuthoredDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["fill-blank", "audio-dictation"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let step = context.step;
        let options = match context
            .saved
            .exercise_configurations
            .get(&step.configuration_id)
        {
            Some(ExerciseConfiguration::FillBlank(options)) => options.0,
            Some(ExerciseConfiguration::AudioDictation(options)) => options.0,
            _ => return html! { <p role="alert">{"Exercise configuration missing"}</p> },
        };

        let on_finish = context.completed_callback();
        let on_assessed = context.assessment_callback();
        {
            let mode = if step.exercise_id == "fill-blank" {
                AuthoredExerciseMode::FillBlank
            } else {
                AuthoredExerciseMode::AudioDictation
            };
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
    }
}
