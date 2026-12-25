use yew::{Callback, Html, Properties, function_component, html};
use std::sync::Arc;
use zipeek_exercises::sentence_builder::*;
use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

mod audio;
mod exercise;

#[derive(Properties, PartialEq)]
pub struct SentenceBuilderProps {
    pub challenge: Arc<BuilderChallenge>,
    pub options: SentenceBuilderOptions,
    pub on_completed: Callback<()>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
}

#[function_component(SentenceBuilder)]
pub fn sentence_builder(props: &SentenceBuilderProps) -> Html {
    if props.challenge.validate().is_err() {
        return html! {
            <p role="alert">
                {"This sentence could not be loaded. Leave Practice and try again."}
            </p>
        };
    }
    html! {
        <exercise::SentenceBuilderExercise
            prompt={props.challenge.clone()}
            options={props.options}
            on_completed={props.on_completed.clone()}
            on_assessed={props.on_assessed.clone()}
        />
    }
}
