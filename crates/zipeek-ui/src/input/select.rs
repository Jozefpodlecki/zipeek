use super::FieldStyle;
use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct SelectFieldProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    pub on_change: Callback<Event>,
    pub children: Children,
    #[prop_or_default]
    pub value: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub title: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(SelectField)]
pub fn select_field(props: &SelectFieldProps) -> Html {
    props.data.apply(html! {
        <select class={classes!(props.style.class(), props.class.clone())} value={props.value.clone()}
            aria-label={props.label.clone()} title={props.title.clone()} id={props.id.clone()}
            disabled={props.disabled} onchange={props.on_change.clone()}>
            {for props.children.iter()}
        </select>
    })
}
