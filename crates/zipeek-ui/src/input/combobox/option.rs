use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ListOptionProps {
    pub id: AttrValue,
    pub class: Classes,
    pub selected: bool,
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
    let onmousedown = props
        .preserve_focus
        .then(|| Callback::from(|event: MouseEvent| event.prevent_default()));
    props.data.apply(html! {
        <button type="button" role="option" id={props.id.clone()} aria-selected={props.selected.to_string()}
            aria-pressed={props.pressed.clone()} disabled={props.disabled} title={props.title.clone()} tabindex="-1"
            class={props.class.clone()} {onmousedown} onclick={props.on_select.clone()}>
            {for props.children.iter()}
        </button>
    })
}
