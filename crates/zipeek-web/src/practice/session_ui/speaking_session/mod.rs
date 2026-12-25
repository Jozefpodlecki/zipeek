use std::rc::Rc;
use yew::prelude::*;
use zipeek_exercises::vocabulary_round::concise_prompt_meaning;

use crate::settings::use_preferences_service;
use crate::speech::SpeakingRecorder;
use super::auto_continue::use_auto_continue;

mod preparation;
pub use preparation::{PreparedSpeaking, SpeakingRequest};

#[derive(Properties, PartialEq)]
pub struct SpeakingRoundProps {
    pub exercise: Rc<PreparedSpeaking>,
    pub on_completed: Callback<()>,
}

#[function_component(SpeakingRound)]
pub fn speaking_round(props: &SpeakingRoundProps) -> Html {
    let typography = use_preferences_service().exercise_typography();
    let matched = use_state_eq(|| false);
    let submitted = use_mut_ref(|| false);
    let on_match = {
        let matched = matched.clone();
        Callback::from(move |value| matched.set(value))
    };
    let complete = {
        let submitted = submitted.clone();
        let on_completed = props.on_completed.clone();
        Callback::from(move |()| {
            if !*submitted.borrow() {
                *submitted.borrow_mut() = true;
                on_completed.emit(());
            }
        })
    };
    use_auto_continue(*matched, complete.clone());
    let exercise = props.exercise.as_ref();
    html! {
        <section
            data-component="speaking-page"
            class="mx-auto w-full max-w-lg space-y-6 text-center"
        >
            <div
                data-component="speaking-target"
                data-exercise-definition="speaking"
                data-exercise-instance={exercise.word.id.to_string()}
                class="space-y-1"
            >
                <p
                    class={classes!("font-semibold", typography.prompt())}
                    lang="zh-Hans"
                >{&exercise.word.simplified}</p>
                if exercise.options.speaking_pinyin {
                    <p class="text-muted">{&exercise.word.pinyin}</p>
                }
                if exercise.options.speaking_meaning {
                    if let Some(gloss) = concise_prompt_meaning(&exercise.word) {
                        <p class="text-sm text-muted">{gloss}</p>
                    }
                }
            </div>
            <SpeakingRecorder
                target={Some(exercise.target.clone())}
                reference={Some(exercise.reference.clone())}
                on_continue={Some(complete)}
                {on_match}
            />
        </section>
    }
}
