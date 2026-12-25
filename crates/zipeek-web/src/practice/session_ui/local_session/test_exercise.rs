use gloo::timers::callback::Timeout;
use std::collections::HashMap;

use yew::prelude::*;

use super::loading_character_hunt::LoadingCharacterHunt;

#[derive(Properties, PartialEq)]
pub struct TestExerciseProps {
    pub duration_ms: u32,
    pub vocabulary: HashMap<String, String>,
    pub on_completed: Callback<()>,
}

#[function_component(TestExercise)]
pub fn test_exercise(props: &TestExerciseProps) -> Html {
    let duration_ms = props.duration_ms.clamp(500, 60_000);
    {
        let on_completed = props.on_completed.clone();
        use_effect_with(duration_ms, move |duration| {
            let timer = Timeout::new(*duration, move || {
                on_completed.emit(());
            });
            move || drop(timer)
        });
    }
    html! {
        <div
            data-test-exercise-session=""
            class="space-y-3"
        >
            <LoadingCharacterHunt vocabulary={props.vocabulary.clone()} />
            <p class="text-center text-xs text-muted">{"Debug exercise: completion will advance to the next session step."}</p>
        </div>
    }
}
