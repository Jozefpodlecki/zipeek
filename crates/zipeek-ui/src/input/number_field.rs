use super::FieldStyle;
use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct NumberFieldProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    pub value: AttrValue,
    #[prop_or_default]
    pub min: Option<AttrValue>,
    #[prop_or_default]
    pub max: Option<AttrValue>,
    #[prop_or_default]
    pub step: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub inputmode: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub on_input: Option<Callback<InputEvent>>,
    #[prop_or_default]
    pub on_change: Option<Callback<Event>>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(NumberField)]
pub fn number_field(props: &NumberFieldProps) -> Html {
    props.data.apply(html! {
        <input type="number" class={classes!(props.style.class(), props.class.clone())} value={props.value.clone()}
            min={props.min.clone()} max={props.max.clone()} step={props.step.clone()}
            aria-label={props.label.clone()} id={props.id.clone()} inputmode={props.inputmode.clone()}
            placeholder={props.placeholder.clone()} disabled={props.disabled}
            oninput={props.on_input.clone()} onchange={props.on_change.clone()} />
    })
}
