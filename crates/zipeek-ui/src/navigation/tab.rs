use super::group::destination;
use crate::attributes::DataAttributes;
use web_sys::{Element, HtmlElement};
use web_sys::wasm_bindgen::JsCast;
use yew::prelude::*;

/// Low-level tab for a compositional tablist (e.g. labelled sections or
/// adjacent close actions). Ordinary selection rows should use TabList.
#[derive(Properties, PartialEq)]
pub struct TabButtonProps {
    pub selected: bool,
    pub class: Classes,
    pub on_select: Callback<()>,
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
    pub children: Children,
}

fn navigate(event: KeyboardEvent) {
    if event.alt_key() || event.ctrl_key() || event.meta_key() { return; }
    let Some(current) = event.target_dyn_into::<Element>().and_then(|element| element.closest("[role='tab']").ok().flatten()) else { return; };
    let Some(group) = current.closest("[role='tablist']").ok().flatten() else { return; };
    let vertical = group.get_attribute("aria-orientation").as_deref() == Some("vertical");
    let key = event.key();
    if (vertical && matches!(key.as_str(), "ArrowRight" | "ArrowLeft")) || (!vertical && matches!(key.as_str(), "ArrowUp" | "ArrowDown")) { return; }
    if !matches!(key.as_str(), "ArrowRight" | "ArrowLeft" | "ArrowUp" | "ArrowDown" | "Home" | "End") { return; }
    let Ok(nodes) = group.query_selector_all("[role='tab']:not(:disabled)") else { return; };
    let buttons = (0..nodes.length()).filter_map(|index| nodes.item(index))
        .filter_map(|node| node.dyn_into::<HtmlElement>().ok())
        .filter(|button| button.closest("[role='tablist']").ok().flatten().as_ref() == Some(&group))
        .collect::<Vec<_>>();
    let Some(index) = buttons.iter().position(|button| button.is_same_node(Some(current.as_ref()))) else { return; };
    let Some(next) = destination(buttons.len(), index, &key, |_| true) else { return; };
    event.prevent_default();
    let _ = buttons[next].focus();
    buttons[next].click();
}

#[function_component(TabButton)]
pub fn tab_button(props: &TabButtonProps) -> Html {
    props.data.apply(html! {
        <button
            type="button"
            role="tab"
            aria-selected={props.selected.to_string()}
            id={props.id.clone()}
            aria-controls={props.controls.clone()}
            tabindex={if props.selected && !props.disabled { "0" } else { "-1" }}
            data-ui="tab-button"
            data-selected={props.selected.to_string()}
            data-disabled={props.disabled.to_string()}
            onkeydown={Callback::from(navigate)}
            class={props.class.clone()}
            disabled={props.disabled}
            aria-label={props.label.clone()}
            title={props.title.clone()}
            onclick={props.on_select.reform(|_: MouseEvent| ())}
        >
            {for props.children.iter()}
        </button>
    })
}
