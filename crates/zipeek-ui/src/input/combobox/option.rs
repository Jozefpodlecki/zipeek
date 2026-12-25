use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ListOptionKind {
    #[default]
    Button,
    Block,
}

#[derive(Properties, PartialEq)]
pub struct ListOptionProps {
    pub id: AttrValue,
    pub class: Classes,
    pub selected: bool,
    #[prop_or_default]
    pub highlighted: bool,
    #[prop_or_default]
    pub kind: ListOptionKind,
    #[prop_or_default]
    pub pressed: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub preserve_focus: bool,
    #[prop_or_default]
    pub on_select: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub data: DataAttributes,
    pub children: Children,
}

#[function_component(ListOption)]
pub fn list_option(props: &ListOptionProps) -> Html {
    let onmousedown = props.preserve_focus.then(|| Callback::from(|event: MouseEvent| event.prevent_default()));
    let selected = props.selected.to_string();
    let highlighted = props.highlighted.to_string();
    let disabled = props.disabled.to_string();
    props.data.apply(match props.kind {
        ListOptionKind::Button => html! {
            <button
                type="button"
                role="option"
                id={props.id.clone()}
                aria-selected={selected.clone()}
                aria-pressed={props.pressed.clone()}
                disabled={props.disabled}
                title={props.title.clone()}
                tabindex="-1"
                data-part="option"
                data-selected={selected}
                data-highlighted={highlighted}
                data-disabled={disabled}
                class={props.class.clone()}
                {onmousedown}
                onclick={props.on_select.clone()}
            >
                {for props.children.iter()}
            </button>
        },
        ListOptionKind::Block => {
            let callback = props.on_select.clone();
            let unavailable = props.disabled;
            let onclick = Callback::from(move |event: MouseEvent| {
                event.prevent_default();
                if !unavailable && let Some(callback) = &callback {
                    callback.emit(event);
                }
            });
            html! {
                <div
                    role="option"
                    id={props.id.clone()}
                    aria-selected={selected.clone()}
                    aria-disabled={disabled.clone()}
                    title={props.title.clone()}
                    data-part="option"
                    data-selected={selected}
                    data-highlighted={highlighted}
                    data-disabled={disabled}
                    class={props.class.clone()}
                    {onmousedown}
                    {onclick}
                >
                    {for props.children.iter()}
                </div>
            }
        }
    })
}
