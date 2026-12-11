use yew::prelude::*;
use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct TabButtonProps {
    pub selected: bool,
    pub class: Classes,
    pub on_select: Callback<MouseEvent>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    #[prop_or_default]
    pub tab_index: Option<AttrValue>,
    #[prop_or_default]
    pub on_keydown: Callback<KeyboardEvent>,
    pub children: Children,
}

#[function_component(TabButton)]
pub fn tab_button(props: &TabButtonProps) -> Html {
    props.data.apply(html! {
        <button type="button" role="tab" aria-selected={props.selected.to_string()}
            id={props.id.clone()} aria-controls={props.controls.clone()} tabindex={props.tab_index.clone()}
            onkeydown={props.on_keydown.clone()}
            class={props.class.clone()} disabled={props.disabled} aria-label={props.label.clone()}
            title={props.title.clone()} onclick={props.on_select.clone()}>
            {for props.children.iter()}
        </button>
    })
}
