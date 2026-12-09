use yew::prelude::*;

use crate::attributes::DataAttributes;

use super::{TextField, TextFieldKind};

#[derive(Properties, PartialEq)]
pub struct SearchFieldProps {
    pub label: AttrValue,
    pub value: AttrValue,
    pub class: Classes,
    pub on_input: Callback<InputEvent>,
    #[prop_or_default]
    pub placeholder: AttrValue,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub maxlength: Option<AttrValue>,
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub on_keydown: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(SearchField)]
pub fn search_field(props: &SearchFieldProps) -> Html {
    html! {
        <TextField
            kind={TextFieldKind::Search}
            label={props.label.clone()}
            value={props.value.clone()}
            class={props.class.clone()}
            on_input={props.on_input.clone()}
            placeholder={props.placeholder.clone()}
            id={props.id.clone()}
            maxlength={props.maxlength.clone()}
            autocomplete={props.autocomplete.clone()}
            disabled={props.disabled}
            node_ref={props.node_ref.clone()}
            on_keydown={props.on_keydown.clone()}
            data={props.data.clone()}
        />
    }
}
