use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct CheckboxProps {
    pub checked: bool,
    pub on_change: Callback<Event>,
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub as_switch: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Checkbox)]
pub fn checkbox(props: &CheckboxProps) -> Html {
    props.data.apply(html! {
        <input type="checkbox" role={props.as_switch.then_some("switch")}
            class={props.class.clone()} checked={props.checked} disabled={props.disabled}
            aria-label={props.label.clone()} onchange={props.on_change.clone()} />
    })
}
