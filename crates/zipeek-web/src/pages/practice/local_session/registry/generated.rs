use crate::pages::practice::generated_session::GeneratedPractice;
use crate::services::practice_session_store::ExerciseConfiguration;
use super::{ExerciseDefinition, ExerciseRenderContext};
use yew::prelude::*;

pub(super) struct GeneratedDefinition;

impl ExerciseDefinition for GeneratedDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &[
            "sentence-translation",
            "image-vocabulary",
            "story-builder",
            "reading-comprehension",
            "conversation-practice",
        ]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let step = context.step;
        let on_scored = context.binary_score_callback();
        {
            if let Some(raw) = &step.generated_instance {
                html! { <GeneratedPractice
                    key={step.id.clone()}
                    raw={raw.clone()}
                    exercise_id={step.exercise_id.clone()}
                    seed={step.instance_seed}
                    narrative_settings={context.saved.exercise_configurations.get(&step.configuration_id).and_then(ExerciseConfiguration::narrative_settings).unwrap_or_default()}
                    show_pinyin={matches!(context.saved.exercise_configurations.get("sentence-translation"), Some(ExerciseConfiguration::SentenceTranslation(options)) if options.show_pinyin)}
                    highlight_boundary_words={matches!(context.saved.exercise_configurations.get("sentence-translation"), Some(ExerciseConfiguration::SentenceTranslation(options)) if options.highlight_boundary_words)}
                    play_source_audio={matches!(context.saved.exercise_configurations.get("sentence-translation"), Some(ExerciseConfiguration::SentenceTranslation(options)) if options.play_source_audio)}
                    on_scored={on_scored.clone()}
                    on_regenerate={context.on_retry.clone()}
                /> }
            } else {
                html! { <p role="alert">{"Generated exercise content is missing."}</p> }
            }
        }
    }
}
