use crate::practice::generated::GeneratedInstance;
use zipeek_application::practice::ExerciseConfiguration;

use super::ExerciseRenderContext;
use crate::practice::session_ui::sentence_transformation::SentenceTransformation;
use yew::prelude::*;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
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
        return html! {
            <p role="alert">
                {"Sentence Transformation configuration is missing or invalid."}
            </p>
        };
    };
    let Some(raw) = step.generated_instance.as_deref() else {
        return html! {
            <p role="alert">
                {"Validated generated transformation content is missing."}
            </p>
        };
    };
    let content = match GeneratedInstance::decode(raw, &step.exercise_id) {
        Ok(GeneratedInstance::SentenceTransformation { content, .. }) => content,
        Ok(_) => {
            log::warn!("Generated transformation has an unexpected exercise type");
            return html! {
                <p role="alert">
                    {"Validated generated transformation content is missing."}
                </p>
            };
        }
        Err(error) => {
            log::warn!("Could not decode generated transformation: {error}");
            return html! {
                <p role="alert">
                    {"Validated generated transformation content is missing."}
                </p>
            };
        }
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
