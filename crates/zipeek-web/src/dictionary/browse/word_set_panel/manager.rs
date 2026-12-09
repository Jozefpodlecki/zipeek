use zipeek_ui::input::TextField;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use crate::shared::ui::ConfirmationDialog;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct WordSetManagerProps {
    pub selected_name: String,
    pub renamed_set: String,
    pub confirm_delete: bool,
    pub on_renamed_set: Callback<InputEvent>,
    pub on_rename: Callback<MouseEvent>,
    pub on_request_delete: Callback<MouseEvent>,
    pub on_cancel_delete: Callback<()>,
    pub on_confirm_delete: Callback<()>,
}

#[function_component(WordSetManager)]
pub fn word_set_manager(props: &WordSetManagerProps) -> Html {
    let on_confirm = props.on_confirm_delete.clone();
    html! {
        <div data-component="word-set-manager" data-manage-word-set="" class="border-t border-line pt-3">
            <div class="flex items-center justify-between gap-2">
                <details class="min-w-0 flex-1" data-word-set-rename-tools="">
                    <summary class="inline-flex min-h-10 cursor-theme-pointer items-center gap-2 rounded-lg border border-line px-3 text-sm font-semibold hover:bg-raised" title="Rename selected set">
                        <Icon data={IconData::LUCIDE_PENCIL} width="16px" height="16px" />
                        {"Rename"}
                    </summary>
                    <div class="mt-2 space-y-2">
                        <label class="block text-xs text-muted" for="rename-word-set-name">{"New set name"}</label>
                        <TextField
                            id="rename-word-set-name"
                            class="min-h-11 w-full rounded-lg border border-line bg-surface px-3 text-sm"
                            maxlength="64"
                            value={props.renamed_set.clone()}
                            on_input={props.on_renamed_set.clone()}
                            placeholder="New name"
                            data={DataAttributes::default().with("data-rename-word-set", "")}
                        />
                        <Button disabled={props.renamed_set.trim().is_empty()} class="min-h-10 rounded-lg bg-brand-action px-3 text-sm font-semibold text-white disabled:opacity-50" on_click={props.on_rename.clone()} data={DataAttributes::default().with("data-confirm-rename-word-set", "")}> {"Save name"} </Button>
                    </div>
                </details>
                <Button class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm text-ink hover:bg-raised" label="Delete selected Word Set" on_click={props.on_request_delete.clone()} data={DataAttributes::default().with("data-delete-word-set", "")}>
                    <Icon data={IconData::LUCIDE_TRASH_2} width="16px" height="16px" />
                    {"Delete"}
                </Button>
            </div>
            if props.confirm_delete {
                <ConfirmationDialog title="Delete Word Set?" description={format!("Delete '{}' from your Word Sets? This cannot be undone.", props.selected_name)} confirm_label="Delete Word Set" on_cancel={props.on_cancel_delete.clone()} {on_confirm} confirm_test_id={Some(AttrValue::from("delete-word-set"))} cancel_test_id={Some(AttrValue::from("delete-word-set"))}/>
            }
        </div>
    }
}
