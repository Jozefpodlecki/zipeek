use crate::word_sets::model::find;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;

use std::collections::BTreeSet;

use crate::platform::database::hooks::use_word_query_service;
use crate::word_sets::hooks::use_word_sets;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::{Word, WordId};

use crate::dictionary::browse::WordSetPanel;
use crate::speech::components::listen_button::ListenButton;
use crate::word_sets::provider::WordSetsCommand;

#[function_component(WordSetsPage)]
pub fn word_sets_page() -> Html {
    let sets = use_word_sets();
    let word_queries = use_word_query_service();
    let selected = sets
        .state
        .target
        .as_ref()
        .and_then(|id| {
            sets.state
                .sets
                .as_ref()
                .ok()
                .and_then(|items| find(items, id))
        })
        .cloned();
    let ids = selected
        .as_ref()
        .map(|set| set.word_ids.clone())
        .unwrap_or_default();
    let result = use_state(|| None::<Result<Vec<Word>, String>>);
    let search = use_state(String::new);
    let on_search = {
        let search = search.clone();
        Callback::from(move |event: InputEvent| {
            search.set(event.target_unchecked_into::<HtmlInputElement>().value());
        })
    };
    {
        let search = search.clone();
        use_effect_with((sets.state.target.clone(), ids.clone()), move |_| {
            search.set(String::new());
        });
    }
    {
        let word_queries = word_queries.clone();
        let result = result.clone();
        use_effect_with(ids.clone(), move |ids| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let ids = ids.clone();
            result.set(None);
            spawn_local(async move {
                let loaded = async {
                    let ids = ids
                        .into_iter()
                        .map(|value| {
                            WordId::try_from(i64::from(value)).map_err(|error| error.to_string())
                        })
                        .collect::<Result<BTreeSet<_>, _>>()?;
                    word_queries
                        .by_ids(&ids)
                        .await
                        .map_err(|error| error.to_string())
                }
                .await;
                if pending.get() {
                    result.set(Some(loaded));
                }
            });
            move || active.set(false)
        });
    }
    let remove = {
        let execute = sets.execute.clone();
        Callback::from(move |id: i32| execute.emit(WordSetsCommand::Toggle(id)))
    };
    let word_set_content = {
        if selected.is_none() {
            html! {
            <div class="flex flex-col items-center justify-center gap-2 py-10 text-muted"><Icon data={IconData::LUCIDE_BOOK_OPEN} width="24px" height="24px" /><span class="text-sm">{"Select a set"}</span></div>}
        } else if ids.is_empty() {
            html! {
            <div class="space-y-3 py-4">
                <p class="text-sm text-muted">{"This set is empty. Add words from Dictionary."}</p>
                <a href="#/browse" class="inline-flex min-h-10 items-center rounded-lg border border-line px-3 text-sm font-semibold text-accent hover:bg-raised" data-word-set-add-words="">{"Browse Dictionary"}</a>
            </div>}
        } else {
            match &*result {
                None => html! {
                <p
                    role="status"
                    class="text-sm text-muted"
                >
                    {"Loading saved vocabulary…"}
                </p>},
                Some(Err(error)) => html! {
                <p
                    role="alert"
                    class="text-sm text-red-500"
                >
                    {error}
                </p>},
                Some(Ok(words)) => {
                    let query = search.trim().to_lowercase();
                    let filtered: Vec<_> = words
                        .iter()
                        .filter(|word| {
                            query.is_empty()
                                || word.simplified.contains(query.as_str())
                                || word.pinyin.to_lowercase().contains(&query)
                                || word
                                    .english
                                    .as_deref()
                                    .unwrap_or_default()
                                    .to_lowercase()
                                    .contains(&query)
                        })
                        .collect();
                    if filtered.is_empty() {
                        html! { <p role="status" class="py-6 text-sm text-muted">{"No words match your search."}</p> }
                    } else {
                        html! {
                        <ul
                            class="divide-y divide-line"
                        >
                            {for filtered.into_iter().map(|word| {
                                let id = word.id.as_i32();
                                let remove = remove.clone();
                                let on_remove_word = Callback::from(move |_| remove.emit(id));
                                html! {
                                    <li
                                        key={id}
                                        class="flex flex-wrap items-center gap-x-3 gap-y-1 py-3 sm:flex-nowrap" data-word-set-word-id={id.to_string()}
                                    >
                                        <strong
                                            lang="zh-Hans"
                                            class="shrink-0 text-lg"
                                        >
                                            {&word.simplified}
                                        </strong>
                                        <span
                                            class="shrink-0 text-sm text-accent"
                                        >
                                            {&word.pinyin}
                                        </span>
                                        <p
                                            class="min-w-[10rem] flex-1 text-sm leading-relaxed text-muted"
                                        >
                                            {word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ")}
                                        </p>
                                        <ListenButton
                                            hanzi={word.simplified.clone()}
                                            compact={true}
                                        />
                                        <button
                                            type="button"
                                            class="grid size-9 shrink-0 place-items-center rounded-lg text-muted transition-colors hover:bg-red-500/10 hover:text-red-500 focus-visible:bg-raised"
                                            data-remove-word-id={id.to_string()}
                                            aria-label={format!("Remove {} from this Word Set", word.simplified)}
                                            title="Remove word"
                                            onclick={on_remove_word}
                                        >
                                            <Icon data={IconData::LUCIDE_TRASH_2} width="17px" height="17px" />
                                        </button>
                                    </li>
                                }
                            })}
                        </ul>
                        }
                    }
                }
            }
        }
    };
    html! {
        <section
            data-component="word-sets-page"
            class="mx-auto flex w-full max-w-7xl flex-col gap-5 py-4"
        >
            <div
                class="grid items-start gap-4 lg:grid-cols-[minmax(16rem,20rem)_minmax(0,1fr)]"
            >
                <WordSetPanel />
                <section
                    class="flex min-w-0 flex-col rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-5"
                    data-word-set-vocabulary=""
                    aria-label="Selected Word Set vocabulary"
                >
                    <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
                        <h2 class="min-w-0 break-words text-xl font-semibold">
                            {selected.as_ref().map(|set| set.name.clone()).unwrap_or_else(|| "My vocabulary".to_owned())}
                        </h2>
                        {selected.as_ref().map(|set| html! {
                            <span class="shrink-0 rounded-lg bg-raised px-3 py-1 text-xs font-semibold text-muted">
                                {format!("{} words", set.word_ids.len())}
                            </span>
                        }).unwrap_or_default()}
                    </div>
                    {if !ids.is_empty() {
                        html! {
                            <label class="mb-3 flex items-center gap-2 rounded-lg border border-line bg-surface px-3">
                                <Icon data={IconData::LUCIDE_SEARCH} width="17px" height="17px" />
                                <span class="sr-only">{"Search words in selected set"}</span>
                                <input data-word-set-search="" type="search" class="min-h-11 min-w-0 flex-1 bg-transparent text-sm outline-none" placeholder="Search Hanzi, pinyin or meaning" value={(*search).clone()} oninput={on_search}/>
                            </label>
                        }
                    } else { Html::default() }}
                    <div data-word-set-scroll="" tabindex="0" role="region" aria-label="Words in selected set" class="max-h-[65vh] min-h-0 overflow-y-auto overscroll-contain pr-2 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent">
                        {word_set_content}
                    </div>
                </section>
            </div>
        </section>
    }
}
