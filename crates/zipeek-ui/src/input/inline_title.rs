use crate::{attributes::DataAttributes, button::IconButton, input::TextField};
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::IconData;

const ACTION: &str = "grid size-9 shrink-0 place-items-center rounded-lg text-muted hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent disabled:opacity-50";

#[derive(Properties, PartialEq)]
pub struct InlineTitleProps {
    pub title: AttrValue,
    pub on_save: Callback<String>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub edit_data: DataAttributes,
    #[prop_or_default]
    pub field_data: DataAttributes,
    #[prop_or_default]
    pub save_data: DataAttributes,
}

#[function_component(InlineTitle)]
pub fn inline_title(props: &InlineTitleProps) -> Html {
    let draft = use_state_eq(|| None::<String>);
    let field = use_node_ref();
    let pencil = use_node_ref();
    let editing = draft.is_some();
    let restore_focus = use_mut_ref(|| false);
    {
        let field = field.clone();
        let pencil = pencil.clone();
        let restore_focus = restore_focus.clone();
        use_effect_with((editing, props.disabled), move |(editing, disabled)| {
            if *editing && !*disabled {
                if let Some(input) = field.cast::<HtmlInputElement>() {
                    let _ = input.focus();
                    input.select();
                }
            } else if !*editing && !*disabled && *restore_focus.borrow() {
                *restore_focus.borrow_mut() = false;
                if let Some(button) = pencil.cast::<web_sys::HtmlElement>() {
                    let _ = button.focus();
                }
            }
        });
    }
    let cancel = {
        let draft = draft.clone();
        let restore_focus = restore_focus.clone();
        Callback::from(move |()| {
            *restore_focus.borrow_mut() = true;
            draft.set(None);
        })
    };
    let save = {
        let draft = draft.clone();
        let cancel = cancel.clone();
        let original = props.title.clone();
        let on_save = props.on_save.clone();
        let disabled = props.disabled;
        Callback::from(move |()| {
            if disabled {
                return;
            }
            if let Some(value) = draft
                .as_ref()
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
            {
                if value != original.as_str() {
                    on_save.emit(value.to_owned());
                }
                cancel.emit(());
            }
        })
    };
    if let Some(value) = draft.as_ref() {
        let on_input = {
            let draft = draft.clone();
            Callback::from(move |e: InputEvent| {
                draft.set(Some(e.target_unchecked_into::<HtmlInputElement>().value()))
            })
        };
        let on_keydown = {
            let cancel = cancel.clone();
            let save = save.clone();
            Callback::from(move |e: KeyboardEvent| {
                if e.is_composing() {
                    return;
                }
                match e.key().as_str() {
                    "Enter" => {
                        e.prevent_default();
                        save.emit(());
                    }
                    "Escape" => {
                        e.prevent_default();
                        cancel.emit(());
                    }
                    _ => (),
                }
            })
        };
        html! { <div class="flex min-w-0 flex-1 items-center gap-1">
            <TextField
                node_ref={field}
                disabled={props.disabled}
                class="min-h-9 min-w-0 flex-1 rounded-lg border border-line bg-surface px-2 text-lg font-semibold"
                label="Collection name"
                maxlength="64"
                value={value.clone()}
                {on_input}
                {on_keydown}
                data={props.field_data.clone()}
            />
            <IconButton
                class={ACTION}
                icon={IconData::LUCIDE_CHECK}
                label="Save name"
                title="Save name (Enter)"
                disabled={props.disabled || value.trim().is_empty()}
                on_click={save.reform(|_: MouseEvent| ())}
                data={props.save_data.clone()}
            />
            <IconButton
                class={ACTION}
                icon={IconData::LUCIDE_X}
                label="Cancel rename"
                title="Cancel (Escape)"
                on_click={cancel.reform(|_: MouseEvent| ())}
            />
        </div> }
    } else {
        let on_click = {
            let draft = draft.clone();
            let title = props.title.clone();
            Callback::from(move |_| draft.set(Some(title.to_string())))
        };
        html! {
            <div class="flex min-w-0 items-center gap-1">
                <h2 class="min-w-0 break-words text-xl font-semibold">
                    {&props.title}
                </h2>
                <IconButton
                    node_ref={pencil}
                    class={ACTION}
                    icon={IconData::LUCIDE_PENCIL}
                    label="Rename collection"
                    title="Rename collection"
                    disabled={props.disabled}
                    data={props.edit_data.clone()}
                    {on_click}
                />
            </div>
        }
    }
}
