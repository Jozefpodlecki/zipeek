use crate::platform::ai::use_ai_runtime;
use crate::platform::browser::use_browser_navigator;
use zipeek_browser::clipboard::copy_hanzi;

use chrono::Utc;
use js_sys::encode_uri_component;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

use crate::dictionary::{WordSpotlightData, WordSpotlightError, WordSpotlightSelection};

mod meaning_navigator;
mod status;
mod word_header;

use crate::dictionary::use_word_query_service;
use yew::prelude::*;

use crate::shared::notifications::use_notification_service;

mod relations;
pub use meaning_navigator::MeaningNavigator;
use relations::SpotlightRelations;
mod actions;
use actions::SpotlightActions;
mod metadata;
use metadata::SpotlightMetadata;
use status::SpotlightStatus;
use word_header::WordSpotlightHeader;

#[derive(Properties, PartialEq)]
pub struct WordSpotlightProps {
    #[prop_or_default]
    pub daily: bool,
}

#[function_component(WordSpotlight)]
pub fn word_spotlight(props: &WordSpotlightProps) -> Html {
    let ai_client = use_ai_runtime();
    let word_queries = use_word_query_service();
    let cap_navigator = use_browser_navigator();
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| {
            *mounted.borrow_mut() = true;
            move || *mounted.borrow_mut() = false
        });
    }
    let day = Utc::now().timestamp().div_euclid(86_400) as u32;
    let refresh = use_state(|| 0_u32);
    let result = use_state(|| None::<Result<WordSpotlightData, WordSpotlightError>>);
    let meaning_index = use_state(|| 0_usize);
    {
        let word_queries = word_queries.clone();
        let meaning_index = meaning_index.clone();
        let result = result.clone();
        let selection = if props.daily {
            WordSpotlightSelection::Daily(day)
        } else {
            WordSpotlightSelection::Random
        };
        use_effect_with((selection, *refresh), move |(selection, _)| {
            let selection = *selection;
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            result.set(None);
            meaning_index.set(0);
            spawn_local(async move {
                let loaded = word_queries.spotlight(selection).await;
                if pending.get() {
                    result.set(Some(loaded));
                }
            });
            move || active.set(false)
        });
    }
    let toast = use_notification_service();
    let on_refresh = {
        let refresh = refresh.clone();
        let meaning_index = meaning_index.clone();
        Callback::from(move |_| {
            meaning_index.set(0);
            refresh.set((*refresh).wrapping_add(1));
        })
    };
    let spotlight_content = {
        match &*result {
            None => html! { <SpotlightStatus /> },
            Some(Err(error)) => html! { <SpotlightStatus error={Some(error.to_string())} /> },
            Some(Ok(WordSpotlightData {
                word,
                meanings,
                relations,
            })) => {
                let link = format!("#/browse?query={}", encode_uri_component(&word.simplified));
                let writing_link = format!("#/write-hanzi?word_id={}", word.id.as_i32());
                let on_copy = {
                    let clipboard = cap_navigator.clipboard();
                    let hanzi = word.simplified.clone();
                    let toast = toast.clone();
                    let mounted = mounted.clone();
                    Callback::from(move |_| {
                        let clipboard = clipboard.clone();
                        let hanzi = hanzi.clone();
                        let toast = toast.clone();
                        let mounted = mounted.clone();
                        spawn_local(async move {
                            let copied = copy_hanzi(&clipboard, &hanzi).await;
                            if !*mounted.borrow() {
                                return;
                            }
                            match copied {
                                Ok(()) => toast.success("Hanzi copied to clipboard"),
                                Err(_) => {
                                    toast.error("Could not copy. Check clipboard permissions.")
                                }
                            }
                        });
                    })
                };
                let meaning = meanings.get((*meaning_index).min(meanings.len().saturating_sub(1)));
                let on_select_meaning = {
                    let meaning_index = meaning_index.clone();
                    Callback::from(move |index: usize| {
                        meaning_index.set(index);
                    })
                };
                let ai_configured = !ai_client.configuration().model.trim().is_empty();
                let sentences_link = format!(
                    "#/sentences?word={}&pinyin={}&meaning={}",
                    encode_uri_component(&word.simplified),
                    encode_uri_component(&word.pinyin),
                    encode_uri_component(
                        &meaning
                            .map(|sense| sense.definition.as_str())
                            .unwrap_or_default()
                    ),
                );
                let word_display_meaning = html! {
                    <MeaningNavigator
                        meanings={meanings.clone()}
                        selected={*meaning_index}
                        on_select={on_select_meaning}
                    />
                };
                html! {
                    <div
                        class="mx-auto flex w-full max-w-2xl flex-col items-center gap-3 text-center"
                    >
                        <WordSpotlightHeader
                            simplified={word.simplified.clone()}
                            traditional={word.traditional.clone()}
                            pinyin={word.pinyin.clone()}
                            on_copy={on_copy}
                        />
                        {word_display_meaning}
                        <SpotlightRelations relations={relations.clone()} />
                        <SpotlightMetadata word={word.clone()} />
                        <SpotlightActions
                            daily={props.daily}
                            on_refresh={on_refresh.clone()}
                            dictionary_link={link}
                            writing_link={writing_link}
                            sentences_link={sentences_link}
                            ai_configured={ai_configured}
                        />
                    </div>
                }
            }
        }
    };
    html! {
        <section
            data-component="word-spotlight"
            data-state={match &*result { None => "loading", Some(Err(_)) => "error", Some(Ok(_)) => "ready" }}
            data-daily-word={if props.daily {"available"} else {"random"}}
            class="relative w-full rounded-2xl border border-line bg-surface/95 px-4 py-5 shadow-lg sm:px-7 sm:py-6"
        >
            {spotlight_content}
        </section>
    }
}
