use std::sync::Arc;

use zipeek_exercises::sentence_builder::*;

use zipeek_application::practice::ExerciseConfiguration;

use super::ExerciseRenderContext;
use crate::practice::session_ui::sentence_builder::SentenceBuilder;
use yew::{Html, html};

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let saved = context.saved;
    let step = context.step;
    let on_finish = context.completed_callback();
    let on_assessed = context.assessment_callback();
    let Some(options) = saved
        .exercise_configurations
        .get(&step.configuration_id)
        .and_then(|config| match config {
            ExerciseConfiguration::SentenceBuilder(options) => Some(*options),
            _ => None,
        })
    else {
        return html! {
            <p role="alert">
                {"Sentence Builder configuration is missing or invalid."}
            </p>
        };
    };
    let ordinal = saved.steps.iter().take_while(|previous| previous.id != step.id)
        .filter(|previous| previous.exercise_id == "sentence-builder").count();
    let challenge = if saved.material.builder_sentences.generated() {
        step.generated_instance.as_deref().and_then(|raw| {
            match zipeek_application::practice::GeneratedInstance::decode(raw, "sentence-builder").ok()? {
                zipeek_application::practice::GeneratedInstance::SentenceBuilder { content } => Some(content),
                _ => None,
            }
        })
    } else if let Some(snapshot) = &saved.builder_sentences {
        snapshot.challenge(saved.scheduling_seed, ordinal).cloned()
    } else {
        let index = prompt_index_for_session(saved.scheduling_seed, ordinal);
        BuilderChallenge::authored(&PROMPTS[index], step.instance_seed).ok()
    };
    let Some(challenge) = challenge else {
        return html! { <p role="alert">{"Sentence Builder material is invalid."}</p> };
    };
    html! {
        <SentenceBuilder
            key={step.id.clone()}
            challenge={Arc::new(challenge)}
            options={options}
            on_completed={on_finish}
            on_assessed={Some(on_assessed)}
        />
    }
}
