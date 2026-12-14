use crate::shared::ui::ConfirmationIntent;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::input::{FieldStyle, SearchFrame, TextField};

use crate::dictionary::use_word_query_service;
use crate::word_sets::use_word_sets;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::{Word, WordId};

use super::WordSetsCommand;
use super::lookup::WordSetLookup;
use crate::app::{Route, use_required_navigator};
use crate::courses::MATERIAL_ACTION_CLASSES;
use crate::shared::ui::SearchActions;
use crate::shared::ui::{ConfirmationDialog, Drawer};
use crate::speech::ListenButton;
use zipeek_ui::input::InlineTitle;

#[function_component(CustomSetContent)]
pub fn custom_set_content() -> Html {
    let sets = use_word_sets();
    let word_queries = use_word_query_service();
    let adding = use_state_eq(|| false);
    let deleting = use_state_eq(|| false);
    let navigator = use_required_navigator();
    let toggle_add = {
        let adding = adding.clone();
        Callback::from(move |_| adding.set(true))
    };
    let close_add = {
        let adding = adding.clone();
        Callback::from(move |()| adding.set(false))
    };
    let request_delete = {
        let deleting = deleting.clone();
        Callback::from(move |_| deleting.set(true))
    };
    let cancel_delete = {
        let deleting = deleting.clone();
        Callback::from(move |()| deleting.set(false))
    };
    let confirm_delete = {
        let sets = sets.clone();
        let deleting = deleting.clone();
        let target = sets.target().clone();
        Callback::from(move |()| {
            deleting.set(false);
            if let Some(set) = target.clone() {
                sets.emit(WordSetsCommand::Delete { set });
            }
        })
    };
    let rename = {
        let sets = sets.clone();
        let target = sets.target().clone();
        Callback::from(move |name: String| {
            if let Some(set) = target.clone() {
                sets.emit(WordSetsCommand::Rename { set, name });
            }
        })
    };
    let practice = {
        let target = sets.target().clone();
        Callback::from(move |_| {
            if let Some(id) = &target {
                let source = format!("saved:{id}");
                if let Err(error) =
                    navigator.push_with_query(&Route::PracticeSetup, &[("source", source.as_str())])
                {
                    log::error!("Could not open Word Set: {error}");
                }
            }
        })
    };
    let selected = sets.selected_set().cloned();
    let ids = selected
        .as_ref()
        .map(|set| set.word_ids.clone())
        .unwrap_or_default();
    let result = use_state(|| None::<(Vec<i32>, Result<Vec<Word>, String>)>);
    let search = use_state(String::new);
    let input = use_node_ref();
    let on_change = {
        let search = search.clone();
        Callback::from(move |text: String| search.set(text.chars().take(128).collect()))
    };
    let on_search = on_change
        .reform(|event: InputEvent| event.target_unchecked_into::<HtmlInputElement>().value());
    {
        let search = search.clone();
        use_effect_with(sets.target().clone(), move |_| {
            search.set(String::new());
        });
    }
    {
        let result = result.clone();
        use_effect_with((word_queries, ids.clone()), move |(word_queries, ids)| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            let ids = ids.clone();
            result.set(None);
            if !ids.is_empty() {
                let word_queries = word_queries.clone();
                spawn_local(async move {
                    let loaded = word_queries
                        .by_ids(ids.iter().copied())
                        .await
                        .map_err(|error| error.to_string());
                    if pending.get() {
                        result.set(Some((ids, loaded)));
                    }
                });
            }
            move || active.set(false)
        });
    }
    let remove = {
        let sets = sets.clone();
        Callback::from(move |id: WordId| {
            if let Some(set) = sets.selected_set() {
                sets.set_membership(set.id.clone(), id, false);
            }
        })
    };
    let word_set_content = {
        if selected.is_none() {
            html! {
            <div class="flex flex-col items-center justify-center gap-2 py-10 text-muted"><Icon data={IconData::LUCIDE_BOOK_OPEN} width="24px" height="24px" /><span class="text-sm">{"Select a set"}</span></div>}
        } else if ids.is_empty() {
            html! {
            <p class="py-4 text-sm text-muted">{"This set is empty."}</p>}
        } else {
            match result
                .as_ref()
                .filter(|(loaded, _)| loaded == &ids)
                .map(|(_, result)| result)
            {
                None => html! {
                <LoadingState class="grid place-items-center py-4" label="Loading saved vocabulary" />},
                Some(Err(error)) => html! {
                <p
                    role="alert"
                    class="text-sm text-danger"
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
                                let word_id = word.id;
                                let on_remove_word = Callback::from(move |_| remove.emit(word_id));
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
                                            pinyin={Some(AttrValue::from(word.pinyin.clone()))}
                                            compact={true}
                                        />
                                        <IconButton class="grid size-9 shrink-0 place-items-center rounded-lg text-muted transition-colors hover:bg-danger/10 hover:text-danger focus-visible:bg-raised disabled:opacity-40" label={format!("Remove {} from this Word Set", word.simplified)} title="Remove word" disabled={sets.busy()} on_click={on_remove_word} data={DataAttributes::default().with("data-remove-word-id", id.to_string())} icon={IconData::LUCIDE_TRASH_2} width="17px" height="17px" />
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
        <section class="flex min-w-0 flex-col rounded-xl border border-line bg-surface p-4" data-word-set-vocabulary="" aria-label="Selected Word Set vocabulary">
            if let Some(set) = selected.as_ref() {
                <div class="mb-3 flex flex-wrap items-center justify-between gap-2" data-target-word-set="" data-selected-word-set-id={set.id.to_string()}>
                    <InlineTitle key={set.id.to_string()} title={set.name.clone()} disabled={sets.busy()} on_save={rename} edit_data={DataAttributes::default().with("data-open-rename-word-set", "")} field_data={DataAttributes::default().with("data-rename-word-set", "")} save_data={DataAttributes::default().with("data-confirm-rename-word-set", "")} />
                    <div class="flex items-center gap-1">
                        <span data-word-set-count={set.word_ids.len().to_string()} class="text-xs text-muted tabular-nums">{format!("{} words", set.word_ids.len())}</span>
                        <IconButton class={MATERIAL_ACTION_CLASSES} icon={IconData::LUCIDE_PLAY} label="Practice this set" title="Practice this set" disabled={set.word_ids.len() < super::MIN_PRACTICE_WORDS} on_click={practice} data={DataAttributes::default().with("data-practice-selected-set", "")} />
                        <IconButton class={MATERIAL_ACTION_CLASSES} icon={IconData::LUCIDE_PLUS} label="Add dictionary words" title="Add dictionary words" disabled={sets.busy()} on_click={toggle_add} data={DataAttributes::default().with("data-word-set-add-words", "")} />
                        <IconButton class={MATERIAL_ACTION_CLASSES} icon={IconData::LUCIDE_TRASH_2} label="Delete Word Set" title="Delete Word Set" disabled={sets.busy()} on_click={request_delete} data={DataAttributes::default().with("data-delete-word-set", "")} />
                    </div>
                </div>
                if *adding {
                    <Drawer title="Add dictionary words" on_close={close_add}>
                        <WordSetLookup key={set.id.to_string()} set={set.clone()} />
                    </Drawer>
                }
                if *deleting {
                    <ConfirmationDialog intent={ConfirmationIntent::Destructive} title="Delete Word Set?" description={format!("Delete '{}' from your Word Sets? This cannot be undone.", set.name)} confirm_label="Delete Word Set" on_cancel={cancel_delete} on_confirm={confirm_delete} confirm_test_id={Some(AttrValue::from("delete-word-set"))} cancel_test_id={Some(AttrValue::from("delete-word-set"))} />
                }
            }
            if !ids.is_empty() {
                <SearchFrame class="mb-3 flex items-center gap-2 rounded-lg border border-line bg-surface px-3" show_icon={true}>
                    <TextField node_ref={input.clone()} label="Search words in selected set" maxlength="128" style={FieldStyle::SearchInline} placeholder="Filter words" value={(*search).clone()} on_input={on_search} data={DataAttributes::default().with("data-word-set-search", "")} />
                    <SearchActions value={(*search).clone()} {input} {on_change} />
                </SearchFrame>
            }
            <div data-word-set-scroll="" tabindex="0" role="region" aria-label="Words in selected set" class="max-h-[65vh] min-h-0 overflow-y-auto overscroll-contain pr-2 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent">{word_set_content}</div>
        </section>
    }
}
