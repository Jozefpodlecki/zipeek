use super::ExerciseRenderContext;
use crate::games::ResumableCharacterHunt;
use yew::prelude::*;
use zipeek_application::practice::ExerciseConfiguration;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let step = context.step;
    let mut query = context.vocabulary_query();
    if let Some(ExerciseConfiguration::CharacterHunt(options)) = context
        .saved
        .exercise_configurations
        .get(&step.configuration_id)
    {
        query.insert("difficulty".into(), options.difficulty.key().into());
    }
    let on_finish = context.completed_callback();
    html! {
        <ResumableCharacterHunt
            key={step.id.clone()}
            vocabulary={query}
            seed={step.instance_seed}
            on_completed={on_finish.clone()}
        />
    }
}
