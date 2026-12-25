use crate::platform::browser::use_browser_document;
use crate::platform::storage::personal_data::PersonalDataService;
use crate::platform::storage::use_local_storage;
use crate::platform::storage::use_opfs_store;
use crate::word_sets::use_word_set_repository;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;

use super::personal_storage_categories::CATEGORIES;

#[derive(Properties, PartialEq)]
pub struct DeletionPanelProps {
    pub message: UseStateHandle<String>,
}

#[function_component(DeletionPanel)]
pub fn deletion_panel(props: &DeletionPanelProps) -> Html {
    let cap_document = use_browser_document();
    let cap_local_storage = use_local_storage();
    let cap_opfs = use_opfs_store();
    let cap_word_sets = use_word_set_repository();
    let personal_data = PersonalDataService::new(
        cap_local_storage.clone(),
        cap_document.clone(),
        cap_opfs.clone(),
        cap_word_sets.clone(),
    );
    let message = props.message.clone();
    let selected = use_state(Vec::<String>::new);
    let confirmation = use_state(String::new);
    let deleting = use_state(|| false);
    let deletion_running = use_mut_ref(|| false);
    let mounted = use_mut_ref(|| true);
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| move || *mounted.borrow_mut() = false);
    }
    let on_confirm = {
        let confirmation = confirmation.clone();
        Callback::from(move |event: InputEvent| {
            confirmation.set(event.target_unchecked_into::<HtmlTextAreaElement>().value())
        })
    };

    let delete = {
        let personal_data = personal_data.clone();
        let selected = selected.clone();
        let confirmation = confirmation.clone();
        let message = message.clone();
        let deleting = deleting.clone();
        let deletion_running = deletion_running.clone();
        let mounted = mounted.clone();
        Callback::from(move |_| {
            if !*mounted.borrow() {
                return;
            }
            if *confirmation != "DELETE" || selected.is_empty() {
                return;
            }
            {
                let mut running = deletion_running.borrow_mut();
                if *running {
                    return;
                }
                *running = true;
            }
            deleting.set(true);
            let categories = (*selected).clone();
            let message = message.clone();
            let confirmation = confirmation.clone();
            let selected = selected.clone();
            let deleting = deleting.clone();
            let deletion_running = deletion_running.clone();
            let personal_data = personal_data.clone();
            let mounted = mounted.clone();
            spawn_local(async move {
                let result = personal_data.delete_selected(&categories).await;
                *deletion_running.borrow_mut() = false;
                if !*mounted.borrow() {
                    return;
                }
                match result {
                    Ok(result) => {
                        message.set(result);
                        confirmation.set(String::new());
                        selected.set(Vec::new());
                    }
                    Err(error) => message.set(error.to_string()),
                }
                deleting.set(false);
            });
        })
    };
    html! {

            <div
                class="space-y-3 rounded-xl border border-red-500/30 p-4"
            >
                <h3
                    class={Typography::Heading.class()}
                >
                    {"Delete selected collections"}
                </h3>
                <p
                    class={Typography::BodyMuted.class()}
                >
                    {"Choose what to erase. This also removes any private snapshot so deleted records cannot be restored from an old local snapshot. Download a backup first if needed."}
                </p>
                {for CATEGORIES.iter().map(|(id, label)| {
                    let value = (*id).to_owned();
                    let checked = selected.contains(&value);
                    let selected = selected.clone();
                    let confirmation = confirmation.clone();
                    let on_toggle_category = Callback::from(move |checked: bool| {
                        let mut next = (*selected).clone();
                        next.retain(|item| item != &value);
                        if checked { next.push(value.clone()); }
                        selected.set(next);
                        confirmation.set(String::new());
                    });
                    html! {
                        <label
                            class="flex items-center gap-2 text-sm"
                        >
                            <Checkbox
                                state={CheckState::from(checked)}
                                on_change={on_toggle_category}
                            />{*label}
                            </label>}
                })}
                <label
                    class="block text-sm"
                    for="personal-delete-confirm"
                >
                    {"Type DELETE to confirm permanent removal"}
                </label>
                <TextArea
                    id="personal-delete-confirm"
                    rows="1"
                    style={FieldStyle::RaisedPadded}
                    value={(*confirmation).clone()}
                    on_input={on_confirm}
                    data={DataAttributes::default().with("data-personal-delete-confirm", "")}
                />
                <Button
                    disabled={*deleting || *confirmation != "DELETE" || selected.is_empty()}
                    class="rounded-lg bg-red-700 px-4 py-3 font-semibold text-white disabled:opacity-50"
                    on_click={delete}
                    data={DataAttributes::default().with("data-personal-delete", "")}
                >
                    {"Delete selected learning data"}
                </Button>
            </div>
    }
}
