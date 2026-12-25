use super::FieldStyle;
use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Properties, PartialEq)]
pub struct TextAreaProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    pub value: AttrValue,
    pub on_input: Callback<InputEvent>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
    #[prop_or_default]
    pub lang: Option<AttrValue>,
    #[prop_or_default]
    pub rows: Option<AttrValue>,
    #[prop_or_default]
    pub maxlength: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub spellcheck: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub on_keydown: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(TextArea)]
pub fn text_area(props: &TextAreaProps) -> Html {
    props.data.apply(html! {
        <textarea
            class={classes!(props.style.class(), props.class.clone())}
            value={props.value.clone()}
            oninput={props.on_input.clone()}
            id={props.id.clone()}
            aria-label={props.label.clone()}
            aria-describedby={props.described_by.clone()}
            lang={props.lang.clone()}
            rows={props.rows.clone()}
            maxlength={props.maxlength.clone()}
            placeholder={props.placeholder.clone()}
            spellcheck={props.spellcheck.clone()}
            disabled={props.disabled}
            ref={props.node_ref.clone()}
            onkeydown={props.on_keydown.clone()}
        />
    })
}
