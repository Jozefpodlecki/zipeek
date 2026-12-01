use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub(super) struct WordSetManagerProps {
    pub selected_name: String,
    pub renamed_set: String,
    pub confirm_delete: bool,
    pub on_renamed_set: Callback<InputEvent>,
    pub on_rename: Callback<MouseEvent>,
    pub on_request_delete: Callback<MouseEvent>,
    pub on_cancel_delete: Callback<()>,
    pub on_confirm_delete: Callback<MouseEvent>,
}

#[function_component(WordSetManager)]
pub(super) fn word_set_manager(props: &WordSetManagerProps) -> Html {
    let cancel_ref = use_node_ref();
    let delete_ref = use_node_ref();
    {
        let cancel_ref = cancel_ref.clone();
        use_effect_with(props.confirm_delete, move |open| {
            if *open {
                if let Some(button) = cancel_ref.cast::<web_sys::HtmlElement>() {
                    let _ = button.focus();
                }
            }
        });
    }
    let on_dialog_keydown = {
        let on_cancel_delete = props.on_cancel_delete.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Escape" {
                event.prevent_default();
                on_cancel_delete.emit(());
            }
        })
    };
    let on_cancel_keydown = {
        let delete_ref = delete_ref.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Tab" && event.shift_key() {
                event.prevent_default();
                if let Some(button) = delete_ref.cast::<web_sys::HtmlElement>() {
                    let _ = button.focus();
                }
            }
        })
    };
    let on_confirm_keydown = {
        let cancel_ref = cancel_ref.clone();
        Callback::from(move |event: KeyboardEvent| {
            if event.key() == "Tab" && !event.shift_key() {
                event.prevent_default();
                if let Some(button) = cancel_ref.cast::<web_sys::HtmlElement>() {
                    let _ = button.focus();
                }
            }
        })
    };
    html! {
        <div data-component="word-set-manager" data-manage-word-set="" class="border-t border-line pt-3">
            <div class="flex items-center justify-between gap-2">
                <details class="min-w-0 flex-1" data-word-set-rename-tools="">
                    <summary class="inline-flex min-h-10 cursor-pointer items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised" title="Rename selected set">
                        <Icon data={IconData::LUCIDE_PENCIL} width="16px" height="16px" />
                        {"Rename"}
                    </summary>
                    <div class="mt-2 space-y-2">
                        <label class="block text-xs text-muted" for="rename-word-set-name">{"New set name"}</label>
                        <input id="rename-word-set-name" data-rename-word-set="" class="min-h-11 w-full rounded-lg border border-line bg-surface px-3 text-sm" maxlength="64" value={props.renamed_set.clone()} oninput={props.on_renamed_set.clone()} placeholder="New name" />
                        <button type="button" data-confirm-rename-word-set="" disabled={props.renamed_set.trim().is_empty()} class="min-h-10 rounded-lg bg-brand-action px-3 text-sm font-semibold text-white disabled:opacity-50" onclick={props.on_rename.clone()}> {"Save name"} </button>
                    </div>
                </details>
                <button type="button" data-delete-word-set="" class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm text-red-400 hover:bg-red-500/10" aria-label="Delete selected Word Set" onclick={props.on_request_delete.clone()}>
                    <Icon data={IconData::LUCIDE_TRASH_2} width="16px" height="16px" />
                    {"Delete"}
                </button>
            </div>
            {if props.confirm_delete {
                html! {
                    <div class="fixed inset-0 z-50 flex items-center justify-center bg-black/70 p-4" role="presentation">
                        <section role="dialog" aria-modal="true" aria-labelledby="word-set-delete-title" aria-describedby="word-set-delete-description" class="w-full max-w-md rounded-2xl border border-line bg-surface p-6 shadow-2xl" onkeydown={on_dialog_keydown}>
                            <div class="flex items-center gap-3 text-red-400">
                                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="22px" height="22px" />
                                <h2 id="word-set-delete-title" class="text-lg font-semibold text-ink">{"Delete Word Set?"}</h2>
                            </div>
                            <p id="word-set-delete-description" class="mt-3 break-words text-sm leading-relaxed text-muted">
                                {format!("Delete “{}” and remove it from your Word Sets? This action cannot be undone.", props.selected_name)}
                            </p>
                            <div class="mt-6 flex justify-end gap-3">
                                <button ref={cancel_ref} type="button" data-cancel-delete-word-set="" onkeydown={on_cancel_keydown} class="min-h-11 rounded-lg border border-line px-4 text-sm font-semibold hover:bg-raised" onclick={props.on_cancel_delete.reform(|_: MouseEvent| ())}>{"Cancel"}</button>
                                <button ref={delete_ref} type="button" data-confirm-delete-word-set="" onkeydown={on_confirm_keydown} class="min-h-11 rounded-lg bg-red-600 px-4 text-sm font-semibold text-white hover:bg-red-700" onclick={props.on_confirm_delete.clone()}>{"Delete Word Set"}</button>
                            </div>
                        </section>
                    </div>
                }
            } else { Html::default() }}
        </div>
    }
}
