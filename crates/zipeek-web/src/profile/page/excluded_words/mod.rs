use crate::platform::storage::use_local_storage;
use wasm_bindgen_futures::spawn_local;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::button::*;
use zipeek_ui::input::*;

mod state;

use gloo::timers::callback::Timeout;
use std::{cell::Cell, rc::Rc};

use crate::dictionary::*;
use crate::profile::exclusions;
use web_sys::{HtmlInputElement, KeyboardEvent};
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::WordId;

use self::state::*;

#[function_component(ExcludedWords)]
pub fn excluded_words() -> Html {
    let notifications = use_notification_bus().exclusions;
    let cap_local_storage = use_local_storage();
    let words = use_word_query_service();
    let search_scope = use_dictionary_search_scope();
    let storage = cap_local_storage.clone();
    let state = use_reducer_eq(move || ExcludedWordsState::new(exclusions::read_saved(&storage)));

    {
        let words = words.clone();
        let state = state.clone();
        use_effect_with((words.clone(), state.ids.clone()), move |(words, ids)| {
            let words = words.clone();
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let ids = ids.clone();
            spawn_local(async move {
                let result = words
                    .by_ids(ids.iter().copied())
                    .await
                    .map_err(|error| error.to_string());
                if pending.get() {
                    state.dispatch(Action::WordsLoaded { ids, result });
                }
            });
            move || live.set(false)
        });
    }

    {
        let words = words.clone();
        let state = state.clone();
        use_effect_with(
            (words.clone(), state.query.clone()),
            move |(words, query)| {
                let live = Rc::new(Cell::new(true));
                let pending = live.clone();
                let query = query.trim().to_owned();
                let operation = (!query.is_empty()).then(|| search_scope.begin(words));
                let timer = operation.as_ref().map(|operation| {
                    let words = operation.queries();
                    Timeout::new(220, move || {
                        spawn_local(async move {
                            let result = words
                                .suggest_words(&query, 12)
                                .await
                                .map_err(|error| error.to_string());
                            if pending.get() {
                                state.dispatch(Action::SuggestionsLoaded { query, result });
                            }
                        });
                    })
                });
                move || {
                    live.set(false);
                    drop(timer);
                    drop(operation);
                }
            },
        );
    }

    {
        let state = state.clone();
        let storage = cap_local_storage.clone();
        let notifications = notifications.clone();
        use_effect_with((), move |_| {
            let subscription =
                notifications.subscribe(move || match exclusions::read_saved_checked(&storage) {
                    Ok(ids) => state.dispatch(Action::ExclusionsSaved(ids)),
                    Err(message) => state.dispatch(Action::SaveFailed(message)),
                });
            move || drop(subscription)
        });
    }
    let save = {
        let state = state.clone();
        let storage = cap_local_storage.clone();
        Callback::from(move |(id, include): (WordId, bool)| {
            let state = state.clone();
            let storage = storage.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                match exclusions::change_saved(&storage, id, include).await {
                    Ok(ids) => {
                        state.dispatch(Action::ExclusionsSaved(ids));
                        notifications.publish();
                    }
                    Err(message) => state.dispatch(Action::SaveFailed(message)),
                }
            });
        })
    };

    let on_input = {
        let state = state.clone();
        Callback::from(move |event: InputEvent| {
            state.dispatch(Action::QueryChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };

    let on_keydown = {
        let state = state.clone();
        let save = save.clone();
        Callback::from(move |event: KeyboardEvent| match event.key().as_str() {
            "ArrowDown" if !state.available().is_empty() => {
                event.prevent_default();
                state.dispatch(Action::SelectionMoved(1));
            }
            "ArrowUp" if !state.available().is_empty() => {
                event.prevent_default();
                state.dispatch(Action::SelectionMoved(-1));
            }
            "Enter" if !state.available().is_empty() => {
                event.prevent_default();
                if let Some(id) = state.selected_word() {
                    save.emit((id, true));
                }
            }
            "Escape" if !state.query.is_empty() => {
                event.prevent_default();
                state.dispatch(Action::ClearQuery);
            }
            _ => {}
        })
    };

    let query_open = !state.query.trim().is_empty();
    html! {
        <section
            data-component="profile-excluded-words"
            class="rounded-2xl border border-line bg-surface p-4 sm:p-5"
        >
            <div class="relative">
                <label
                    for="profile-exclude-search"
                    class="sr-only"
                >{"Find a word to exclude"}</label>
                <div class="flex items-center gap-2 rounded-xl border border-line bg-raised/40 px-3 focus-within:border-accent">
                    <Icon
                        data={IconData::LUCIDE_SEARCH}
                        width="18px"
                        height="18px"
                    />
                    <Combobox
                        id="profile-exclude-search"
                        search=true
                        expanded={query_open}
                        controls="profile-exclude-options"
                        autocomplete="off"
                        placeholder="Search Chinese, pinyin or English…"
                        value={state.query.clone()}
                        on_input={on_input}
                        on_keydown={on_keydown}
                        class="min-h-11 min-w-0 flex-1 bg-transparent text-sm outline-none"
                    />
                </div>
                {if !query_open { Html::default() } else {
                    html! { <OptionList id="profile-exclude-options" class="absolute z-20 mt-1 max-h-56 w-full overflow-y-auto rounded-xl border border-line bg-surface p-1 shadow-xl">
                        {match &state.suggestions {
                            QueryState::Idle | QueryState::Loading => html! {
                                <li
                                    role="status"
                                    class="px-3 py-2 text-sm text-muted"
                                >
                                    {"Searching…"}
                                </li>
                            },
                            QueryState::Failed(message) => html! {
                                <li
                                    role="alert"
                                    class="px-3 py-2 text-sm text-danger"
                                >
                                    {message}
                                </li>
                            },
                            QueryState::Ready(items) if items.is_empty() => html! {
                                <li class="px-3 py-2 text-sm text-muted">
                                    {"No matches"}
                                </li>
                            },
                            QueryState::Ready(items) => html! { <> {for items.iter().enumerate().map(|(index, word)| {
                                let id = word.id;
                                let excluded = state.ids.contains(&id);
                                let save = save.clone();
                                let onclick = Callback::from(move |_| save.emit((id, true)));
                                html! { <OptionItem key={word.id.as_i32()} selected={index == state.selected}>
                                    <Button
                                        on_click={onclick}
                                        disabled={excluded}
                                        class={classes!("flex", "w-full", "items-center", "gap-3", "rounded-lg", "px-3", "py-2", "text-left", "hover:bg-raised", "disabled:opacity-50", if index == state.selected { "bg-raised" } else { "" })}
                                    >
                                        <strong
                                            lang="zh-Hans"
                                            class="shrink-0 text-lg"
                                        >{&word.simplified}</strong>
                                        <span class="shrink-0 text-sm text-accent">{&word.pinyin}</span>
                                        <span class="min-w-0 flex-1 truncate text-sm text-muted">{word.english.as_deref().unwrap_or("")}</span>
                                        {if excluded { html! {
                                            <Icon
                                                data={IconData::LUCIDE_CHECK}
                                                width="16px"
                                                height="16px"
                                            />
                                        } } else { Html::default() }}
                                    </Button>
                                </OptionItem> }
                            })} </> },
                        }}
                    </OptionList> }
                }}
            </div>
            {if let Some(message) = &state.error { html! {
                <p
                    role="alert"
                    class="mt-2 text-sm text-danger"
                >
                    {message}
                </p>
            } } else { Html::default() }}
            {match &state.words {
                ListState::Loading => html! {
                    <p
                        role="status"
                        class="mt-4 text-sm text-muted"
                    >
                        {"Loading…"}
                    </p>
                },
                ListState::Failed(message) => html! {
                    <p
                        role="alert"
                        class="mt-4 text-sm text-danger"
                    >
                        {message}
                    </p>
                },
                ListState::Ready(items) if items.is_empty() => html! {
                    <div class="flex flex-col items-center gap-2 py-10 text-muted">
                        <Icon
                            data={IconData::LUCIDE_SEARCH}
                            width="24px"
                            height="24px"
                        />
                        <span class="text-sm">
                            {"No excluded words"}
                        </span>
                    </div>
                },
                ListState::Ready(items) => html! { <ul class="mt-4 divide-y divide-line">
                    {for items.iter().map(|word| {
                        let id = word.id;
                        let save = save.clone();
                        let on_remove = Callback::from(move |_| save.emit((id, false)));
                        html! { <li key={word.id.as_i32()} class="flex min-h-14 items-center gap-3 py-2">
                            <strong
                                lang="zh-Hans"
                                class="text-lg"
                            >{&word.simplified}</strong>
                            <span class="text-sm text-accent">{&word.pinyin}</span>
                            <span class="min-w-0 flex-1 truncate text-sm text-muted">{word.english.as_deref().unwrap_or("")}</span>
                            <IconButton
                                title="Remove exclusion"
                                label={format!("Remove {} from exclusions", word.simplified)}
                                class="grid size-10 shrink-0 place-items-center rounded-lg text-muted hover:bg-raised hover:text-ink"
                                on_click={on_remove}
                                icon={IconData::LUCIDE_X}
                                width="18px"
                                height="18px"
                            />
                        </li> }
                    })}
                </ul> },
            }}
        </section>
    }
}
