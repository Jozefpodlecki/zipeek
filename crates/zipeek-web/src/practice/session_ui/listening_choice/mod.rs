mod question;
mod state;

use std::{cell::Cell, collections::BTreeSet, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::WordId;
use zipeek_exercises::listening_choice::{ListeningWord, prepare};

use crate::app::hooks::use_app_environment;
use crate::platform::database::hooks::use_word_query_service;
use crate::word_sets::hooks::use_word_sets;
use crate::shared::randomness::random_seed;
use crate::word_sets::model::WordSetId;
use crate::word_sets::model::find;
use question::QuestionView;
use state::{Action, ListeningState, VocabularyState};

#[function_component(ListeningChoicePage)]
pub fn listening_choice_page() -> Html {
    let word_queries = use_word_query_service();
    let sets = use_word_sets();
    let environment = use_app_environment();
    let selected_set = use_state(|| None::<WordSetId>);
    let state = use_reducer_eq(ListeningState::default);
    let saved_sets = sets.state.sets.as_ref().ok();
    let ids = saved_sets
        .and_then(|items| {
            selected_set
                .as_ref()
                .and_then(|id| find(items, id))
                .or_else(|| if selected_set.is_none() { items.first() } else { None })
        })
        .map(|set| set.word_ids.clone())
        .unwrap_or_default();

    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        let speech = environment.speech.clone();
        use_effect_with(ids, move |ids| {
            let active = Rc::new(Cell::new(true));
            let still_active = active.clone();
            let ids = ids.clone();
            let _ = speech.cancel();
            state.dispatch(Action::LoadStarted);
            let state = state.clone();
            spawn_local(async move {
                let result = async {
                    let ids = ids
                        .iter()
                        .map(|id| WordId::try_from(i64::from(*id)).map_err(|error| error.to_string()))
                        .collect::<Result<BTreeSet<_>, _>>()?;
                    word_queries
                        .practice_eligible_by_ids(&ids)
                        .await
                        .map_err(|error| error.to_string())
                }
                .await;
                if still_active.get() {
                    state.dispatch(Action::LoadFinished(result));
                }
            });
            move || {
                active.set(false);
                let _ = speech.cancel();
            }
        });
    }

    let change_set = {
        let selected_set = selected_set.clone();
        Callback::from(move |event: Event| {
            let input: HtmlSelectElement = event.target_unchecked_into();
            if let Ok(id) = input.value().parse() {
                selected_set.set(Some(id));
            }
        })
    };
    let next_question = {
        let speech = environment.speech.clone();
        let state = state.clone();
        Callback::from(move |_| {
            let _ = speech.cancel();
            let VocabularyState::Ready(words) = &state.vocabulary else {
                state.dispatch(Action::Fail("Select a saved Word Set with available vocabulary".into()));
                return;
            };
            let candidates = words.iter().map(|word| ListeningWord {
                id: word.id.as_i32(),
                hanzi: word.simplified.clone(),
            }).collect::<Vec<_>>();
            let question = random_seed()
                .and_then(|seed| prepare(&candidates, seed).map_err(|error| format!(
                    "Cannot create listening question: {error:?}. A Word Set needs at least three distinct Chinese words."
                )));
            match question {
                Ok(question) => state.dispatch(Action::SetQuestion(question)),
                Err(reason) => state.dispatch(Action::Fail(reason)),
            }
        })
    };
    let play = {
        let state = state.clone();
        let speech = environment.speech.clone();
        Callback::from(move |_| {
            if let Some(question) = &state.question {
                match speech.speak_mandarin(&question.spoken_hanzi) {
                    Ok(()) => state.dispatch(Action::ClearError),
                    Err(error) => state.dispatch(Action::Fail(format!(
                        "Mandarin speech unavailable: {error:?}"
                    ))),
                }
            }
        })
    };
    let choose = {
        let state = state.clone();
        Callback::from(move |id: i32| state.dispatch(Action::Choose(id)))
    };
    let pool_status = match &state.vocabulary {
        VocabularyState::Loading => html! { <p role="status">{"Loading saved vocabulary…"}</p> },
        VocabularyState::Failed(error) => html! { <p role="alert">{error}</p> },
        VocabularyState::Ready(words) if words.len() < 3 => html! {
            <p role="status">{"This set needs at least three distinct words."}</p>
        },
        VocabularyState::Ready(_) => Html::default(),
    };
    let has_words = matches!(&state.vocabulary, VocabularyState::Ready(words) if words.len() >= 3);
    html! {
        <section
            data-component="listening-choice-page"
            data-listening-choice=""
            class="mx-auto max-w-3xl space-y-5 rounded-2xl border border-line bg-surface p-5"
        >
            <header class="space-y-2">
                <h1 class="text-2xl font-semibold">{"Listening practice"}</h1>
                <p class="text-sm text-muted">
                    {"Listen to Mandarin and choose the matching Chinese word. Audio is generated by your browser and may depend on available voices."}
                </p>
            </header>
            <label class="flex max-w-sm flex-col gap-1 text-sm">
                {"Word Set"}
                <select
                    class="rounded-lg border border-line bg-raised p-2"
                    onchange={change_set}
                    value={selected_set.as_ref().map(ToString::to_string)
                        .or_else(|| saved_sets.and_then(|sets| sets.first()).map(|set| set.id.to_string()))
                        .unwrap_or_default()}
                >
                    {for saved_sets.into_iter().flatten().map(|set| html! {
                        <option value={set.id.to_string()} key={set.id.to_string()}>
                            {format!("{} ({} words)", set.name, set.word_ids.len())}
                        </option>
                    })}
                </select>
            </label>
            {if saved_sets.is_some_and(|items| items.is_empty()) {
                html! { <p role="status" class="text-sm text-muted">
                    {"Create a Word Set in Browse before starting listening practice."}
                </p> }
            } else { Html::default() }}
            {pool_status}
            {if let Some(question) = &state.question {
                html! {
                    <QuestionView
                        question={question.clone()}
                        answer={state.answer}
                        on_play={play}
                        on_choose={choose}
                    />
                }
            } else { Html::default() }}
            <button
                type="button"
                class="inline-flex size-11 items-center justify-center rounded-lg border border-line bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent"
                title={if state.question.is_some() {"Next question"} else {"Start listening"}} aria-label={if state.question.is_some() {"Next question"} else {"Start listening"}}
                data-action="next-question"
                onclick={next_question}
                disabled={!has_words}
            >
                <Icon data={if state.question.is_some() {IconData::LUCIDE_ARROW_RIGHT} else {IconData::LUCIDE_PLAY}} width="20" height="20" />
            </button>
            {if let Some(error) = &state.error {
                html! { <p role="alert" class="text-sm text-red-400">{error}</p> }
            } else { Html::default() }}
        </section>
    }
}
