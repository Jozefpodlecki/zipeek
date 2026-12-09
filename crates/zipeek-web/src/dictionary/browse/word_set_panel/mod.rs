use zipeek_ui::typography::Typography;
use zipeek_ui::button::{Button, ButtonKind};
use zipeek_ui::input::TextField;
mod backup;
pub use backup::WordSetsBackupPage;
mod feedback;
mod manager;
use zipeek_ui::attributes::DataAttributes;
use self::{feedback::WordSetMessages, manager::WordSetManager};
use crate::app::Route;
use crate::app::use_required_navigator;
use crate::word_sets::use_word_sets;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::word_sets;
use crate::word_sets::WordSetsCommand;

#[function_component(WordSetPanel)]
pub fn word_set_panel() -> Html {
    let sets = use_word_sets();
    let navigator = use_required_navigator();
    let open_selected_in_practice = {
        let navigator = navigator.clone();
        let target = sets.target().clone();
        Callback::from(move |_| {
            let Some(target) = &target else {
                return;
            };
            let source = format!("saved:{target}");
            if let Err(error) =
                navigator.push_with_query(&Route::PracticeSetup, &[("source", source.as_str())])
            {
                log::error!("Could not open selected Word Set in Practice: {error}");
            }
        })
    };
    let set_name = use_state(String::new);
    let renamed_set = use_state(String::new);
    let confirm_delete = use_state(|| false);
    {
        let confirm_delete = confirm_delete.clone();
        let renamed_set = renamed_set.clone();
        use_effect_with(sets.target().clone(), move |_| {
            confirm_delete.set(false);
            renamed_set.set(String::new());
        });
    }

    let on_set_name = {
        let set_name = set_name.clone();
        Callback::from(move |event: InputEvent| {
            set_name.set(event.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let on_renamed_set = {
        let renamed_set = renamed_set.clone();
        Callback::from(move |event: InputEvent| {
            renamed_set.set(event.target_unchecked_into::<HtmlInputElement>().value())
        })
    };
    let on_rename = {
        let sets = sets.clone();
        let renamed_set = renamed_set.clone();
        Callback::from(move |_: MouseEvent| {
            sets.emit(WordSetsCommand::Rename((*renamed_set).clone()));
            renamed_set.set(String::new());
        })
    };
    let on_request_delete = {
        let confirm_delete = confirm_delete.clone();
        Callback::from(move |_: MouseEvent| confirm_delete.set(true))
    };
    let on_cancel_delete = {
        let confirm_delete = confirm_delete.clone();
        Callback::from(move |()| confirm_delete.set(false))
    };
    let on_confirm_delete = {
        let sets = sets.clone();
        let confirm_delete = confirm_delete.clone();
        Callback::from(move |()| {
            if *confirm_delete {
                sets.emit(WordSetsCommand::Delete);
                confirm_delete.set(false);
            }
        })
    };
    let on_reload = {
        let sets = sets.clone();
        Callback::from(move |_| sets.reload())
    };
    let selected_name = sets.selected_set().map(|set| set.name.clone());
    let target_word_content = selected_name.as_ref().map(|name| {
        html! {
            <WordSetManager
                selected_name={name.clone()}
                renamed_set={(*renamed_set).clone()}
                confirm_delete={*confirm_delete}
                on_renamed_set={on_renamed_set}
                {on_rename}
                {on_request_delete}
                {on_cancel_delete}
                {on_confirm_delete}
            />
        }
    });
    let selected_word_set_details = if let (Ok(saved), Some(id)) = (sets.snapshot(), sets.target())
    {
        if let Some(set) = word_sets::find(saved, id) {
            html! {
                <Button class="min-h-11 w-full rounded-lg bg-brand-action px-3 text-sm font-semibold text-white disabled:opacity-50" on_click={open_selected_in_practice} disabled={set.word_ids.is_empty()} data={DataAttributes::default().with("data-practice-selected-set", "")}>
                    {"Practice this set"}
                </Button>
            }
        } else {
            Html::default()
        }
    } else {
        Html::default()
    };
    let saved_word_set_details = if let Ok(saved) = sets.snapshot() {
        html! {
            <div class="space-y-1" role="group" aria-label="My Word Sets">
                {for saved.iter().map(|set| {
                    let id = set.id.clone();
                    let chosen = sets.target().as_ref() == Some(&id);
                    let sets = sets.clone();
                    let confirm_delete = confirm_delete.clone();
                    let renamed_set = renamed_set.clone();
                    let on_select = Callback::from(move |_| {
                        sets.select(Some(id.clone()));
                        confirm_delete.set(false);
                        renamed_set.set(String::new());
                    });
                    html! {
                        <button
                            type="button"
                            key={set.id.to_string()}
                            data-word-set-option={set.id.to_string()}
                            data-selected={chosen.to_string()}
                            aria-current={chosen.then_some("true")}
                            title={set.name.clone()}
                            class={classes!("flex", "min-h-11", "w-full", "items-center", "justify-between", "gap-2", "rounded-lg", "px-3", "py-2", "text-left", "text-sm", "transition-colors", "hover:bg-raised", "focus-visible:ring-2", "focus-visible:ring-accent", if chosen { "bg-accent-soft" } else { "" })}
                            onclick={on_select}
                        >
                            <span class="min-w-0 break-words">{&set.name}</span>
                            <span class="shrink-0 text-xs text-muted">{set.word_ids.len()}</span>
                        </button>
                    }
                })}
            </div>
        }
    } else {
        Html::default()
    };
    html! {
        <aside
            data-component="word-set-panel"
            class="flex min-h-0 flex-col gap-4 rounded-2xl border border-line bg-surface p-4 shadow-sm sm:p-5"
        >
            <div class="flex items-center justify-between gap-2">
                <h2 class={Typography::SectionTitle.class()}>{"Word sets"}</h2>
            </div>
            <form class="flex items-center gap-2" onsubmit={Callback::from({
                let sets = sets.clone();
                let set_name = set_name.clone();
                move |event: SubmitEvent| {
                    event.prevent_default();
                    if !set_name.trim().is_empty() {
                        sets.emit(WordSetsCommand::Create((*set_name).clone()));
                        set_name.set(String::new());
                    }
                }
            })}>
                <label class="sr-only" for="new-word-set-name">{"New Word Set name"}</label>
                <TextField
                    id="new-word-set-name"
                    class="min-h-11 min-w-0 flex-1 rounded-lg border border-line bg-surface px-3 text-sm"
                    maxlength="64"
                    value={(*set_name).clone()}
                    on_input={on_set_name}
                    placeholder="My vocabulary"
                    data={DataAttributes::default().with("data-new-word-set", "")}
                />
                <Button kind={ButtonKind::Submit} data={DataAttributes::default().with("data-create-word-set", "")} class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50" label="Create Word Set" title="New Word Set" disabled={sets.snapshot().is_err() || set_name.trim().is_empty()}>
                    <Icon data={IconData::LUCIDE_PLUS} width="17px" height="17px" />
                </Button>
            </form>
            <WordSetMessages load_error={sets.snapshot().as_ref().err().cloned()} feedback={sets.feedback().clone()} on_reload={on_reload}/>
            <div class="min-h-0 space-y-2" data-component="word-set-selector">
                <nav data-word-set-options="" aria-label="My Word Sets" class="max-h-64 overflow-y-auto overscroll-contain pr-1 lg:max-h-[min(42vh,22rem)]">
                    {saved_word_set_details}
                </nav>
            </div>
            {selected_word_set_details}
            {target_word_content}
        </aside>
    }
}
