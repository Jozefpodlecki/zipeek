use super::FieldStyle;
use yew::prelude::*;

use crate::attributes::DataAttributes;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TextFieldKind {
    #[default]
    Text,
    Search,
    Url,
    Password,
}

impl TextFieldKind {
    const fn native_type(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Search => "search",
            Self::Url => "url",
            Self::Password => "password",
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct TextFieldProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub style: FieldStyle,
    pub value: AttrValue,
    pub on_input: Callback<InputEvent>,
    #[prop_or_default]
    pub kind: TextFieldKind,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub described_by: Option<AttrValue>,
    #[prop_or_default]
    pub invalid: Option<AttrValue>,
    #[prop_or_default]
    pub maxlength: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    #[prop_or_default]
    pub inputmode: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub on_keydown: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub on_blur: Option<Callback<FocusEvent>>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(TextField)]
pub fn text_field(props: &TextFieldProps) -> Html {
    props.data.apply(html! {
        <input
            type={props.kind.native_type()}
            class={classes!("text-field", props.style.class(), props.class.clone())}
            value={props.value.clone()}
            oninput={props.on_input.clone()}
            id={props.id.clone()}
            aria-label={props.label.clone()}
            aria-describedby={props.described_by.clone()}
            aria-invalid={props.invalid.clone()}
            maxlength={props.maxlength.clone()}
            placeholder={props.placeholder.clone()}
            autocomplete={props.autocomplete.clone()}
            inputmode={props.inputmode.clone()}
            disabled={props.disabled}
            ref={props.node_ref.clone()}
            onkeydown={props.on_keydown.clone()}
            onblur={props.on_blur.clone()}
        />
    })
}
