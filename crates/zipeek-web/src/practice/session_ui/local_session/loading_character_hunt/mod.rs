use crate::dictionary::use_word_query_service;
use web_sys::console::debug_1;
use web_sys::console::warn_1;
mod board;
mod state;

use std::{cell::Cell, collections::HashMap, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use zipeek_plugin_web::practice::repository::use_practice_repository;

use self::{board::HuntBoard, state::*};

#[derive(Properties, PartialEq)]
pub struct LoadingCharacterHuntProps {
    pub vocabulary: HashMap<String, String>,
}

#[function_component(LoadingCharacterHunt)]
pub fn loading_character_hunt(props: &LoadingCharacterHuntProps) -> Html {
    let word_queries = use_practice_repository();
    let dictionary = use_word_query_service();
    let state = use_reducer_eq(HuntState::default);

    {
        let word_queries = word_queries.clone();
        let state = state.clone();
        use_effect_with(props.vocabulary.clone(), move |vocabulary| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let vocabulary = vocabulary.clone();
            state.dispatch(HuntAction::Begin(vocabulary.clone()));
            spawn_local(async move {
                let result = async {
                    let selected = match word_queries.load_words(&vocabulary, false, None).await {
                        Ok(words) => targets_from_words(words),
                        Err(error) => {
                            warn_1(
                                &format!("[practice.waiting_hunt] selected_pool_failed reason={error} fallback=hsk2_level1").into(),
                            );
                            Vec::new()
                        }
                    };
                    if selected.len() >= 2 {
                        debug_1(
                            &format!("[practice.waiting_hunt] selected_pool_ready candidates={}", selected.len()).into(),
                        );
                        return Ok(selected);
                    }
                    debug_1(
                        &format!("[practice.waiting_hunt] selected_pool_insufficient candidates={} fallback=hsk2_level1", selected.len()).into(),
                    );
                    let fallback = dictionary
                        .game_words_for_hsk(2, 1)
                        .await
                        .map_err(|error| error.to_string())?;
                    let targets = targets_from_words(fallback);
                    if targets.len() < 2 {
                        Err("Dictionary has too few single-character words for Character Hunt".to_owned())
                    } else {
                        debug_1(
                            &format!("[practice.waiting_hunt] fallback_ready candidates={}", targets.len()).into(),
                        );
                        Ok(targets)
                    }
                }
                .await;
                if pending.get() {
                    if let Err(error) = &result {
                        warn_1(
                            &format!(
                                "[practice.waiting_hunt] dictionary_load_failed reason={error}"
                            )
                            .into(),
                        );
                    }
                    state.dispatch(HuntAction::Loaded { vocabulary, result });
                }
            });
            move || active.set(false)
        });
    }

    let on_select = {
        let state = state.clone();
        Callback::from(move |index: usize| state.dispatch(HuntAction::Select(index)))
    };
    let targets = if state.vocabulary == props.vocabulary {
        match &state.load {
            HuntLoad::Ready(targets) => Some(targets),
            HuntLoad::Loading | HuntLoad::Failed => None,
        }
    } else {
        None
    };

    html! {
        <section
            data-practice-generation-status=""
            class="mx-auto w-full max-w-lg rounded-3xl border border-line bg-surface/95 px-4 py-4 shadow-xl backdrop-blur sm:px-5"
        >
            <header
                class="flex flex-col items-center text-center"
                role="status"
                aria-live="polite"
            >
                <span
                    class="loading-spinner mb-2"
                    aria-hidden="true"
                />
                <h2 class="text-lg font-semibold text-ink">{"Preparing your exercise"}</h2>
            </header>
            {if let Some(targets) = targets {
                html! {
                    <HuntBoard
                        targets={targets.clone()}
                        round={state.round}
                        incorrect_tile={state.incorrect_tile}
                        on_select={on_select}
                    />
                }
            } else {
                html! {
                    <p
                        class="mt-3 text-center text-xs text-muted"
                        data-character-hunt-loading=""
                        aria-live="polite"
                    >
                        {match &state.load {
                            HuntLoad::Loading => "Finding characters for the waiting game…",
                            HuntLoad::Failed => "Character Hunt is unavailable for this vocabulary.",
                            HuntLoad::Ready(_) => "",
                        }}
                    </p>
                }
            }}
        </section>
    }
}
