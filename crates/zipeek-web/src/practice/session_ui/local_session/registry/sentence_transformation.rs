use crate::practice::generated::GeneratedInstance;
use crate::practice::session_store::ExerciseConfiguration;

use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::practice::session_ui::sentence_transformation::SentenceTransformation;
use yew::prelude::*;

pub struct SentenceTransformationDefinition;

impl ExerciseDefinition for SentenceTransformationDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["sentence-transformation"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let saved = context.saved;
        let step = context.step;
        let on_finish = context.completed_callback();
        let on_assessed = context.assessment_callback();
        let Some(options) = saved
            .exercise_configurations
            .get(&step.configuration_id)
            .and_then(|config| match config {
                ExerciseConfiguration::SentenceTransformation(options) => Some(*options),
                _ => None,
            })
        else {
            return html! { <p role="alert">{"Sentence Transformation configuration is missing or invalid."}</p> };
        };
        let Some(GeneratedInstance::SentenceTransformation { content }) = step
            .generated_instance
            .as_deref()
            .and_then(|raw| GeneratedInstance::decode(raw, &step.exercise_id).ok())
        else {
            return html! { <p role="alert">{"Validated generated transformation content is missing."}</p> };
        };
        html! {
            <SentenceTransformation
                item={content}
                key={step.id.clone()}
                seed={step.instance_seed}
                options={options}
                on_completed={on_finish.clone()}
                on_assessed={Some(on_assessed)}
            />
        }
    }
}
