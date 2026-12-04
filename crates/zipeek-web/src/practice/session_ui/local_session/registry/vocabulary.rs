use crate::practice::options::VocabularyExerciseOptions;
use crate::practice::session_store::ExerciseConfiguration;

use super::{ExerciseDefinition, ExerciseRenderContext};
use crate::practice::session_ui::vocabulary_exercises::VocabularyExercisePage;
use yew::prelude::*;

pub struct VocabularyDefinition;

impl ExerciseDefinition for VocabularyDefinition {
    fn ids(&self) -> &'static [&'static str] {
        &["type", "character-builder", "word-mosaics"]
    }

    fn render(&self, context: &ExerciseRenderContext<'_>) -> Html {
        let saved = context.saved;
        let step = context.step;
        let query = context.query.clone();
        let on_assessed = context.assessment_callback();
        let on_hanzi_ready_change = context.on_hanzi_ready_change.clone();
        let options = match step.exercise_id.as_str() {
            "word-mosaics" => {
                let Some(ExerciseConfiguration::WordMosaics(options)) =
                    saved.exercise_configurations.get(&step.configuration_id)
                else {
                    return html! { <p role="alert">{"Word Mosaics configuration missing"}</p> };
                };
                VocabularyExerciseOptions::WordMosaics(options.0)
            }
            "type" | "character-builder" => {
                let config = saved.exercise_configurations.get(&step.configuration_id);
                let valid = matches!(
                    (step.exercise_id.as_str(), config),
                    ("type", Some(ExerciseConfiguration::TypeExercise(_)))
                        | (
                            "character-builder",
                            Some(ExerciseConfiguration::CharacterBuilder(_))
                        )
                );
                if !valid {
                    return html! { <p role="alert">{"Vocabulary exercise configuration is missing or invalid."}</p> };
                }
                let Some(options) = config.and_then(|config| config.vocabulary_options()) else {
                    return html! { <p role="alert">{"Vocabulary exercise configuration is missing or invalid."}</p> };
                };
                options
            }
            _ => return html! { <p role="alert">{"Unsupported vocabulary exercise."}</p> },
        };
        html! {
            <VocabularyExercisePage
                key={step.id.clone()}
                session_query={Some(query)}
                on_assessed={Some(on_assessed)}
                on_review_change={on_hanzi_ready_change}
                instance_seed={step.instance_seed}
                exercise_options={options}
            />
        }
    }
}
