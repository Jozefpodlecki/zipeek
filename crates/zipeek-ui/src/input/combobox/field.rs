use crate::attributes::DataAttributes;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ComboboxProps {
    pub class: Classes,
    pub value: AttrValue,
    pub expanded: bool,
    pub on_input: Callback<InputEvent>,
    pub on_keydown: Callback<KeyboardEvent>,
    #[prop_or_default]
    pub search: bool,
    #[prop_or_default]
    pub multiline: bool,
    #[prop_or_default]
    pub on_select: Option<Callback<Event>>,
    #[prop_or_default]
    pub id: Option<AttrValue>,
    #[prop_or_default]
    pub label: Option<AttrValue>,
    #[prop_or_default]
    pub controls: Option<AttrValue>,
    #[prop_or_default]
    pub active_id: Option<AttrValue>,
    #[prop_or_default]
    pub placeholder: Option<AttrValue>,
    #[prop_or_default]
    pub autocomplete: Option<AttrValue>,
    #[prop_or_default]
    pub maxlength: Option<AttrValue>,
    #[prop_or_default]
    pub node_ref: NodeRef,
    #[prop_or_default]
    pub on_focus: Option<Callback<FocusEvent>>,
    #[prop_or_default]
    pub on_blur: Option<Callback<FocusEvent>>,
    #[prop_or_default]
    pub on_keyup: Option<Callback<KeyboardEvent>>,
    #[prop_or_default]
    pub on_click: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub disabled: bool,
    #[prop_or_default]
    pub invalid: bool,
    #[prop_or_default]
    pub lang: Option<AttrValue>,
    #[prop_or_default]
    pub autocapitalize: Option<AttrValue>,
    #[prop_or_default]
    pub spellcheck: Option<AttrValue>,
    #[prop_or_default]
    pub data: DataAttributes,
}

#[function_component(Combobox)]
pub fn combobox(props: &ComboboxProps) -> Html {
    if props.multiline {
        return props.data.apply(html! {
            <textarea
                rows="1"
                aria-multiline="true"
                role="combobox"
                aria-autocomplete="list"
                id={props.id.clone()}
                aria-label={props.label.clone()}
                aria-expanded={props.expanded.to_string()}
                aria-controls={props.controls.clone()}
                aria-activedescendant={props.active_id.clone()}
                class={props.class.clone()}
                value={props.value.clone()}
                placeholder={props.placeholder.clone()}
                autocomplete={props.autocomplete.clone()}
                maxlength={props.maxlength.clone()}
                ref={props.node_ref.clone()}
                lang={props.lang.clone()}
                autocapitalize={props.autocapitalize.clone()}
                spellcheck={props.spellcheck.clone()}
                aria-invalid={props.invalid.then_some("true")}
                data-ui="combobox"
                data-part="input"
                data-state={if props.expanded { "open" } else { "closed" }}
                data-disabled={props.disabled.to_string()}
                data-invalid={props.invalid.to_string()}
                disabled={props.disabled}
                oninput={props.on_input.clone()}
                onkeydown={props.on_keydown.clone()}
                onkeyup={props.on_keyup.clone()}
                onclick={props.on_click.clone()}
                onfocus={props.on_focus.clone()}
                onblur={props.on_blur.clone()}
                onselect={props.on_select.clone()}
            />
        });
    }
    props.data.apply(html! {
        <input
            type={if props.search { "search" } else { "text" }}
            role="combobox"
            aria-autocomplete="list"
            id={props.id.clone()}
            aria-label={props.label.clone()}
            aria-expanded={props.expanded.to_string()}
            aria-controls={props.controls.clone()}
            aria-activedescendant={props.active_id.clone()}
            class={props.class.clone()}
            value={props.value.clone()}
            placeholder={props.placeholder.clone()}
            autocomplete={props.autocomplete.clone()}
            maxlength={props.maxlength.clone()}
            ref={props.node_ref.clone()}
            lang={props.lang.clone()}
            autocapitalize={props.autocapitalize.clone()}
            spellcheck={props.spellcheck.clone()}
            aria-invalid={props.invalid.then_some("true")}
            data-ui="combobox"
            data-part="input"
            data-state={if props.expanded { "open" } else { "closed" }}
            data-disabled={props.disabled.to_string()}
            data-invalid={props.invalid.to_string()}
            disabled={props.disabled}
            oninput={props.on_input.clone()}
            onkeydown={props.on_keydown.clone()}
            onkeyup={props.on_keyup.clone()}
            onclick={props.on_click.clone()}
            onfocus={props.on_focus.clone()}
            onblur={props.on_blur.clone()}
        />
    })
}
