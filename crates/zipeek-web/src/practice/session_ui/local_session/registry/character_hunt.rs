use super::ExerciseRenderContext;
use crate::games::ResumableCharacterHunt;
use yew::prelude::*;

pub fn render(context: &ExerciseRenderContext<'_>) -> Html {
    let step = context.step;
    let query = context.vocabulary_query();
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
