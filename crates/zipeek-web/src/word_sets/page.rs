use crate::app::*;
use crate::courses::MATERIAL_ACTION_CLASSES;
use crate::dictionary::use_word_query_service;
use crate::shared::ui::*;
use zipeek_plugin_web::speech::ListenButton;
use crate::word_sets::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_core::WordId;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::feedback::LoadingState;
use zipeek_ui::input::InlineTitle;

use super::WordSetsCommand;
use super::lookup::*;
use super::members::use_member_rows;

#[function_component(CustomSetContent)]
pub fn custom_set_content() -> Html {
    let sets = use_word_sets();
    let word_queries = use_word_query_service();
    let deleting = use_state_eq(|| false);
    let navigator = use_required_navigator();
    let input = use_node_ref();
    let request = use_reducer_eq(LookupReducer::default);
    let focus_add = {
        let input = input.clone();
        Callback::from(move |_| focus_search(&input))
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
    let rows = use_member_rows(word_queries, ids.clone());
    let filtered = request.request().matching_members(rows.words.as_slice());
    let action_class = classes!(MATERIAL_ACTION_CLASSES, "max-lg:size-12");
    let remove = {
        let sets = sets.clone();
        Callback::from(move |id: WordId| {
            if let Some(set) = sets.selected_set() {
                sets.set_membership(set.id.clone(), id, false);
            }
        })
    };
    let word_set_content = if selected.is_none() {
        html! {
            <div class="flex flex-col items-center justify-center gap-2 py-10 text-muted">
                <Icon
                    data={IconData::LUCIDE_BOOK_OPEN}
                    width="24px"
                    height="24px"
                />
                <span class="text-sm">{"Select a set"}</span>
            </div>
        }
    } else if ids.is_empty() {
        html! {
            <p class="py-4 text-sm text-muted">{"This set is empty. Search for dictionary words above to start your collection."}</p>
        }
    } else {
        html! {
            <>
                if let Some(error) = &rows.error {
                    <div
                        role="alert"
                        class="flex min-w-0 items-center gap-2 py-2 text-sm text-danger"
                    >
                        <span class="min-w-0 flex-1 break-words">{error}</span>
                        <IconButton
                            class={action_class.clone()}
                            icon={IconData::LUCIDE_REFRESH_CW}
                            label="Reload saved vocabulary"
                            on_click={rows.retry.clone()}
                        />
                    </div>
                }
                if rows.loading {
                    <LoadingState
                        class="grid place-items-center py-4"
                        label="Loading saved vocabulary"
                    />
                }
                if !rows.loading && rows.error.is_none() && rows.words.len() < ids.len() {
                    <p
                        role="status"
                        class="py-2 text-sm text-muted"
                    >{"Some saved words are unavailable in the installed dictionary. Membership has been preserved."}</p>
                }
                if filtered.is_empty() && !rows.loading && rows.error.is_none() && !request.request().text().trim().is_empty() {
                    <p
                        role="status"
                        class="py-6 text-sm text-muted"
                    >{"No words match your search."}</p>
                }
                <ul class="divide-y divide-line">
                    {for filtered.into_iter().map(|word| {
                        let id = word.id.as_i32();
                        let word_id = word.id;
                        let remove = remove.clone();
                        let on_remove_word = Callback::from(move |_| remove.emit(word_id));
                        let pending = selected.as_ref().is_some_and(|set| sets.pending_membership(&set.id) == Some((word_id, false)));
                        html! {
                            <li
                                key={id}
                                class="flex min-w-0 items-center gap-2 py-3"
                                data-word-set-word-id={id.to_string()}
                                aria-busy={pending.then_some("true")}
                            >
                                <div class="min-w-0 flex-1 space-y-1 lg:flex lg:items-baseline lg:gap-3 lg:space-y-0">
                                    <div class="flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-1">
                                        <strong
                                            lang="zh-Hans"
                                            class="break-words text-lg"
                                        >{&word.simplified}</strong>
                                        <span class="break-words text-sm text-accent">{&word.pinyin}</span>
                                    </div>
                                    <p class="min-w-0 flex-1 break-words text-sm leading-relaxed text-muted">{word.english.as_deref().unwrap_or("Meaning unavailable").replace('|', " · ")}</p>
                                </div>
                                <div class="flex shrink-0 items-center gap-1">
                                    <ListenButton
                                        hanzi={word.simplified.clone()}
                                        pinyin={Some(AttrValue::from(word.pinyin.clone()))}
                                        compact=true
                                        class="max-lg:size-12"
                                    />
                                    <IconButton
                                        class="grid size-9 max-lg:size-12 shrink-0 place-items-center rounded-lg text-muted transition-colors hover:bg-danger/10 hover:text-danger focus-visible:bg-raised disabled:opacity-40"
                                        label={format!("Remove {} from this Word Set", word.simplified)}
                                        title="Remove word"
                                        disabled={sets.busy()}
                                        busy={pending.then_some(AttrValue::from("true"))}
                                        on_click={on_remove_word}
                                        data={DataAttributes::default().with("data-remove-word-id", id.to_string())}
                                        icon={IconData::LUCIDE_TRASH_2}
                                        width="17px"
                                        height="17px"
                                    />
                                </div>
                            </li>
                        }
                    })}
                </ul>
            </>
        }
    };
    html! {
        <section
            class="flex min-w-0 flex-col rounded-xl border border-line bg-surface p-3 sm:p-4"
            data-word-set-vocabulary=""
            aria-label="Selected Word Set vocabulary"
        >
            if let Some(set) = selected.as_ref() {
                <div
                    class="mb-3 flex flex-wrap items-center justify-between gap-2"
                    data-target-word-set=""
                    data-selected-word-set-id={set.id.to_string()}
                >
                    <InlineTitle
                        key={set.id.to_string()}
                        title={set.name.clone()}
                        disabled={sets.busy()}
                        on_save={rename}
                        edit_data={DataAttributes::default().with("data-open-rename-word-set", "")}
                        field_data={DataAttributes::default().with("data-rename-word-set", "")}
                        save_data={DataAttributes::default().with("data-confirm-rename-word-set", "")}
                    />
                    <div class="flex items-center gap-1">
                        <span
                            data-word-set-count={set.word_ids.len().to_string()}
                            class="text-xs text-muted tabular-nums"
                        >{format!("{} words", set.word_ids.len())}</span>
                        <IconButton
                            class={action_class.clone()}
                            icon={IconData::LUCIDE_PLAY}
                            label="Practice this set"
                            title="Practice this set"
                            disabled={set.word_ids.len() < super::MIN_PRACTICE_WORDS}
                            on_click={practice}
                            data={DataAttributes::default().with("data-practice-selected-set", "")}
                        />
                        <IconButton
                            class={action_class.clone()}
                            icon={IconData::LUCIDE_PLUS}
                            label="Find or add words"
                            title="Find or add words"
                            disabled={sets.busy()}
                            on_click={focus_add}
                            data={DataAttributes::default().with("data-word-set-add-words", "")}
                        />
                        <IconButton
                            class={action_class.clone()}
                            icon={IconData::LUCIDE_TRASH_2}
                            label="Delete Word Set"
                            title="Delete Word Set"
                            disabled={sets.busy()}
                            on_click={request_delete}
                            data={DataAttributes::default().with("data-delete-word-set", "")}
                        />
                    </div>
                </div>
                <WordSetLookup
                    key={set.id.to_string()}
                    set={set.clone()}
                    request={request.clone()}
                    input={input.clone()}
                    members={rows.words.clone()}
                />
                if let Some(WordSetsFeedback::Error(message)) = sets.feedback() {
                    <p
                        role="alert"
                        class="mb-2 text-xs text-danger lg:hidden"
                    >{message}</p>
                }
                if *deleting {
                    <ConfirmationDialog
                        intent={ConfirmationIntent::Destructive}
                        title="Delete Word Set?"
                        description={format!("Delete '{}' from your Word Sets? This cannot be undone.", set.name)}
                        confirm_label="Delete Word Set"
                        on_cancel={cancel_delete}
                        on_confirm={confirm_delete}
                        confirm_test_id={Some(AttrValue::from("delete-word-set"))}
                        cancel_test_id={Some(AttrValue::from("delete-word-set"))}
                    />
                }
            }
            <div
                data-word-set-scroll=""
                tabindex="0"
                role="region"
                aria-label="Words in selected set"
                class="min-h-0 min-w-0 lg:max-h-[65vh] lg:overflow-y-auto lg:overscroll-contain lg:pr-2 focus-visible:outline focus-visible:outline-2 focus-visible:outline-accent"
            >{word_set_content}</div>
        </section>
    }
}
